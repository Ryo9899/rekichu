//! JPL DE440 を用いた太陽・月の地心黄道経度計算
//!
//! `tools/convert-de440`で生成した`de440_*.bin`をバイナリに埋め込み（build.rsを参照）、
//! 初回の呼び出しで一度だけ形式を確かめ、埋め込んだバイト列からそのつど係数を読んで、
//! [`solar_longitude`] / [`lunar_longitude`] を提供する。
//!
//! # 座標変換の流れ
//! DE440 は ICRF（赤道 J2000.0）で位置を提供する。
//!
//! 1. チェビシェフ多項式で XYZ 位置を取得
//! 2. ε₀=23.439291° の X 軸回転で黄道 J2000.0 へ
//! 3. IAU1976 一般歳差 pA を加算して当代黄道 λ へ
//! 4. [`nutation()`] で Δψ を加算（見かけ黄道経度）
//! 5. 太陽のみ光行差補正 −κ/R を適用

use std::sync::OnceLock;

use crate::{angle, date};

// エラー型

/// DE440 データのカバー範囲外の JDE が指定されたエラー
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("JDE {jde:.1} は DE440 のカバー範囲外です（{t_start:.1} ～ {t_end:.1}）")]
pub struct OutOfRangeError {
    /// 評価しようとした JDE
    pub jde: f64,
    /// DE440 データの開始 JDE
    pub t_start: f64,
    /// DE440 データの終了 JDE
    pub t_end: f64,
}

// 定数

/// DE440 の地球/月質量比（変換ツールの出力値）
const EMRAT: f64 = 81.300_568_221_497_22;

/// 1 AU [km]（DE440のヘッダーの値。IAU 2012の定義値）
const AU_KM: f64 = 149_597_870.7;

/// J2000.0 の平均黄道傾斜角 [rad]
const EPS_J2000: f64 = 23.439_291_111_1_f64 * std::f64::consts::PI / 180.0;

/// 光行差定数 κ [arcsec]（Meeus Chap.25）
const KAPPA_ARCSEC: f64 = 20.4898;

const ARCSEC_TO_RAD: f64 = std::f64::consts::PI / (180.0 * 3600.0);

/// 変換済みバイナリ。build.rsがSHA-256を確かめてから`OUT_DIR`に置いたものを埋め込む
static EMB_BIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/de440_emb.bin"));
static MOON_BIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/de440_moon.bin"));
static SUN_BIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/de440_sun.bin"));

// データ構造

/// 1レコード（1区間）。係数はバイト列を指したまま持つ
struct Record {
    t_start: f64,
    t_end: f64,
    /// チェビシェフ係数（リトルエンディアンの`f64`）を [x_0..nc, y_0..nc, z_0..nc] の順で格納
    coeffs: &'static [[u8; 8]],
}

/// 1天体分のデータ。埋め込んだバイト列をヒープにコピーせず、レコードをそのつど読む
struct BodyData {
    n_records: usize,
    n_coeffs: usize,
    /// ヘッダーを除いたレコード部分を8バイトずつ区切ったもの。レコードは等間隔で、t_startの昇順
    words: &'static [[u8; 8]],
    /// 最初のレコードのt_start
    t_start: f64,
    /// 最後のレコードのt_end
    t_end: f64,
    /// 1レコードの幅 [日]（最初のレコードの値）
    interval: f64,
}

impl BodyData {
    /// 1レコードの語数: t_start, t_end, 係数(n_coeffs × 3成分)
    fn record_words(&self) -> usize {
        2 + self.n_coeffs * 3
    }

    /// `i`番目のレコードを返す。`i`は`n_records`未満であること。
    fn record(&self, i: usize) -> Record {
        let rw = self.record_words();
        let (times, coeffs) = self.words[i * rw..(i + 1) * rw].split_at(2);
        Record {
            t_start: f64::from_le_bytes(times[0]),
            t_end: f64::from_le_bytes(times[1]),
            coeffs,
        }
    }
}

struct De440 {
    emb: BodyData,
    moon: BodyData,
    sun: BodyData,
}

static DE440: OnceLock<De440> = OnceLock::new();

// バイナリの解析

/// 変換済みバイナリの形式が正しくないエラー
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
enum FormatError {
    #[error("ヘッダー（8バイト）より短い: {0}バイト")]
    TooShort(usize),
    #[error("レコードが0件")]
    NoRecords,
    #[error("サイズがヘッダーと合わない（期待 {expected}バイト、実際 {actual}バイト）")]
    SizeMismatch { expected: usize, actual: usize },
}

/// 変換済みバイナリの形式を確かめて、それを指す [`BodyData`] を返す。係数はコピーしない。
///
/// 形式: `u32 n_records, u32 n_coeffs`のあとに、`f64 t_start, f64 t_end, f64 coeffs[n_coeffs × 3]`がn_records回並ぶ。
///
/// - `bytes: &[u8]` — バイナリ全体
/// - returns: [`BodyData`]。形式が正しくなければ `Err(FormatError)`。
fn parse_body(bytes: &'static [u8]) -> Result<BodyData, FormatError> {
    let read_u32 = |at: usize| {
        let b: [u8; 4] = bytes[at..at + 4]
            .try_into()
            .expect("4バイトのスライスを取っている");
        u32::from_le_bytes(b) as usize
    };
    if bytes.len() < 8 {
        return Err(FormatError::TooShort(bytes.len()));
    }
    let (n_records, n_coeffs) = (read_u32(0), read_u32(4));
    if n_records == 0 {
        return Err(FormatError::NoRecords);
    }

    // 1レコード: t_start(8) + t_end(8) + coeffs(n_coeffs × 3成分 × 8)
    let record_bytes = 16 + n_coeffs * 3 * 8;
    let expected = 8 + n_records * record_bytes;
    if bytes.len() != expected {
        return Err(FormatError::SizeMismatch {
            expected,
            actual: bytes.len(),
        });
    }

    // 大きさを確かめたので、レコード部分はちょうど8バイトで割り切れる
    let (words, _) = bytes[8..].as_chunks::<8>();
    // 範囲と幅は最初と最後のレコードだけから決める。全レコードが等間隔かを
    // ここで確かめると埋め込みデータの全ページを触ることになるので、
    // 埋め込みデータのテストで確かめ、find_recordでも引いたレコードを確かめる
    let time = |word: usize| f64::from_le_bytes(words[word]);
    let last_t_end = (n_records - 1) * (record_bytes / 8) + 1;
    Ok(BodyData {
        n_records,
        n_coeffs,
        words,
        t_start: time(0),
        t_end: time(last_t_end),
        interval: time(1) - time(0),
    })
}

/// 初回の呼び出しで一度だけ解析した DE440 データへの参照を返す。
///
/// - returns: 静的参照 `&De440`。
fn de440() -> &'static De440 {
    // build.rsがSHA-256を確かめたデータなので、形式は必ず正しい（docs.rsのビルドは計算を実行しない）
    const VERIFIED: &str = "build.rsがSHA-256を確かめた変換済みデータは正しい形式をもつ";
    DE440.get_or_init(|| De440 {
        emb: parse_body(EMB_BIN).expect(VERIFIED),
        moon: parse_body(MOON_BIN).expect(VERIFIED),
        sun: parse_body(SUN_BIN).expect(VERIFIED),
    })
}

// チェビシェフ評価

/// クレンショー法でチェビシェフ多項式 Σ c[k]·T_k(x) を評価する。
///
/// - `c: &[[u8; 8]]` — チェビシェフ係数（リトルエンディアンの`f64`）
/// - `x: f64`        — 評価点（[-1, 1] に正規化済み）
/// - returns: 多項式の値。
fn chebyshev(c: &[[u8; 8]], x: f64) -> f64 {
    let n = c.len();
    if n == 0 {
        return 0.0;
    }
    let coeff = |i: usize| f64::from_le_bytes(c[i]);
    let two_x = 2.0 * x;
    let (mut d1, mut d2) = (0.0_f64, 0.0_f64);
    for i in (1..n).rev() {
        let d0 = coeff(i) + two_x * d1 - d2;
        d2 = d1;
        d1 = d0;
    }
    coeff(0) + x * d1 - d2
}

/// JDE を含むレコードを返す。レコードは等間隔なので、番号を割り算で求める。
///
/// - `body: &BodyData` — 探索対象の天体データ
/// - `jde: f64`        — 評価する JDE
/// - returns: 対応するレコード。範囲外は `Err(OutOfRangeError)`。
fn find_record(body: &BodyData, jde: f64) -> Result<Record, OutOfRangeError> {
    let (t_start, t_end) = (body.t_start, body.t_end);
    if !(t_start..t_end).contains(&jde) {
        return Err(OutOfRangeError {
            jde,
            t_start,
            t_end,
        });
    }
    // 範囲の中なので商は0以上。最後のレコードの終わりの近くで丸めて
    // n_recordsになることがあっても、最後のレコードに収める
    // （parse_bodyがレコード0件のデータを拒否しているので、n_records - 1は0以上）
    let i = (((jde - t_start) / body.interval) as usize).min(body.n_records - 1);
    let rec = body.record(i);
    assert!(
        (rec.t_start..rec.t_end).contains(&jde),
        "レコードは等間隔で隙間がない（埋め込みデータのテストで確かめている）: \
         JDE {jde}に{i}番目のレコード[{}, {})を引いた",
        rec.t_start,
        rec.t_end,
    );
    Ok(rec)
}

/// チェビシェフ補間でXYZ位置ベクトルを返す。係数はJPLのままkm単位。
///
/// - `body: &BodyData` — 天体データ
/// - `jde: f64`        — 評価する JDE
/// - returns: `[x, y, z]`位置ベクトル [km]。範囲外は`Err(OutOfRangeError)`。
fn position_km(body: &BodyData, jde: f64) -> Result<[f64; 3], OutOfRangeError> {
    let rec = find_record(body, jde)?;
    let nc = body.n_coeffs;
    // 区間 [t_start, t_end] を [-1, 1] に正規化
    let x = 2.0 * (jde - rec.t_start) / (rec.t_end - rec.t_start) - 1.0;
    Ok([
        chebyshev(&rec.coeffs[0..nc], x),
        chebyshev(&rec.coeffs[nc..2 * nc], x),
        chebyshev(&rec.coeffs[2 * nc..], x),
    ])
}

// 座標変換

/// ICRF XYZ を見かけの地心黄道経度（度）に変換する。
///
/// - `xyz: [f64; 3]`            — ICRF 位置ベクトル
/// - `jde: f64`                 — 評価 JDE（歳差・章動計算に使用）
/// - `sun_dist_au: Option<f64>` — 太陽距離 [AU]。`Some` のとき光行差補正を適用。
/// - returns: 見かけの地心黄道経度（度）。
fn icrf_to_apparent_lon(xyz: [f64; 3], jde: f64, sun_dist_au: Option<f64>) -> f64 {
    let [x, y, z] = xyz;

    // 1. ICRF → 黄道 J2000.0（X 軸回転 ε₀）
    let cos_e = EPS_J2000.cos();
    let sin_e = EPS_J2000.sin();
    let y_ecl = y * cos_e + z * sin_e;
    let lon_j2000 = y_ecl.atan2(x); // [rad]

    // 2. IAU1976 一般歳差 pA [rad]
    //    pA ≈ (5029.0966 + 1.8155·T)·T  [arcsec]  (Lieske et al. 1977)
    let t = (jde - 2_451_545.0) / 36525.0;
    let p_rad = (5029.0966 + 1.8155 * t) * t * ARCSEC_TO_RAD;
    let lon_date = lon_j2000 + p_rad;

    // 3. 章動 Δψ
    let jde_t = date::JulianDateEphemeris::wrap(jde);
    let (delta_psi, _) = nutation(&jde_t);
    let lon_apparent = lon_date + delta_psi;

    // 4. 光行差（太陽のみ）: Δλ = −κ / R [rad]
    let lon_final = match sun_dist_au {
        Some(r) => lon_apparent - KAPPA_ARCSEC * ARCSEC_TO_RAD / r,
        None => lon_apparent,
    };

    angle::wrap_360(lon_final.to_degrees())
}

// 公開 API

/// DE440 を使って太陽の見かけ地心黄道経度（度）を返す。
///
/// - `jde: f64` — 評価 JDE
/// - returns: 太陽黄道経度（度）。DE440 範囲外は `Err(OutOfRangeError)`。
pub fn solar_longitude(jde: f64) -> Result<f64, OutOfRangeError> {
    let d = de440();

    let emb = position_km(&d.emb, jde)?;
    let moon = position_km(&d.moon, jde)?;
    let sun = position_km(&d.sun, jde)?;

    // 地球（重心）= EMB − 月 / (1 + EMRAT)
    let s = 1.0 / (1.0 + EMRAT);
    let earth = [
        emb[0] - moon[0] * s,
        emb[1] - moon[1] * s,
        emb[2] - moon[2] * s,
    ];

    // 地心太陽ベクトル
    let geo_sun = [sun[0] - earth[0], sun[1] - earth[1], sun[2] - earth[2]];

    // 太陽距離 [AU]。光行差κ/RのRはAUで与える
    let dist_km = (geo_sun[0].powi(2) + geo_sun[1].powi(2) + geo_sun[2].powi(2)).sqrt();

    Ok(icrf_to_apparent_lon(geo_sun, jde, Some(dist_km / AU_KM)))
}

/// DE440 を使って月の地心黄道経度（度）を返す。
///
/// - `jde: f64` — 評価 JDE
/// - returns: 月黄道経度（度）。DE440 範囲外は `Err(OutOfRangeError)`。
pub fn lunar_longitude(jde: f64) -> Result<f64, OutOfRangeError> {
    let moon = position_km(&de440().moon, jde)?;
    Ok(icrf_to_apparent_lon(moon, jde, None))
}

// 章動

/// IAU 1980 簡略版（5項）による章動を返す（精度 ±0.5 arcsec、Meeus Chap.22）。
///
/// - `jde: &JulianDateEphemeris` — 評価 JDE
/// - returns: `(Δψ, Δε)` — 黄経章動・黄道傾斜角章動（ラジアン）。
fn nutation(jde: &date::JulianDateEphemeris) -> (f64, f64) {
    let t = jde.julian_cent();

    let omega =
        angle::wrap_360(125.044_52 - 1_934.136_261 * t + t * t * (0.002_070_8 + t / 450_000.0));
    let l_sun = angle::wrap_360(280.466_5 + 36000.7698 * t);
    let l_moon = angle::wrap_360(218.316_5 + 481_267.881_3 * t);

    let omega_r = omega.to_radians();
    let l_sun2_r = (2.0 * l_sun).to_radians();
    let l_moon2_r = (2.0 * l_moon).to_radians();

    let delta_psi_arcsec = -17.20 * omega_r.sin() - 1.32 * l_sun2_r.sin() - 0.23 * l_moon2_r.sin()
        + 0.21 * (2.0 * omega_r).sin();
    let delta_eps_arcsec = 9.20 * omega_r.cos() + 0.57 * l_sun2_r.cos() + 0.10 * l_moon2_r.cos()
        - 0.09 * (2.0 * omega_r).cos();

    const ARCSEC_TO_RAD: f64 = std::f64::consts::PI / (180.0 * 3600.0);
    (
        delta_psi_arcsec * ARCSEC_TO_RAD,
        delta_eps_arcsec * ARCSEC_TO_RAD,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// n_records件・係数n_coeffs個のバイナリを作る（係数はレコード番号と同じ値）。
    /// 埋め込みデータと同じく`'static`で返す（テストの小さなデータなので、リークさせてよい）
    fn body_bytes(n_records: u32, n_coeffs: u32) -> &'static [u8] {
        let header = [n_records, n_coeffs].into_iter().flat_map(u32::to_le_bytes);
        let records = (0..n_records).flat_map(|i| {
            let t = 2_451_545.0 + 32.0 * i as f64;
            [t, t + 32.0]
                .into_iter()
                .chain(std::iter::repeat_n(i as f64, n_coeffs as usize * 3))
                .flat_map(f64::to_le_bytes)
        });
        header.chain(records).collect::<Vec<_>>().leak()
    }

    #[test]
    fn parse_body_reads_records() {
        let body = parse_body(body_bytes(2, 3)).expect("正しい形式");
        assert_eq!(body.n_coeffs, 3);
        assert_eq!(body.n_records, 2);
        let rec = body.record(1);
        assert_eq!((rec.t_start, rec.t_end), (2_451_577.0, 2_451_609.0));
        let coeffs: Vec<f64> = rec.coeffs.iter().map(|b| f64::from_le_bytes(*b)).collect();
        assert_eq!(coeffs, vec![1.0; 9]);
    }

    /// 区間の始まりはその区間、終わりは次の区間に入る。最後の区間の終わりは範囲外
    #[test]
    fn find_record_picks_interval_containing_jde() {
        let body = parse_body(body_bytes(3, 1)).expect("正しい形式");
        let start_of = |jde| find_record(&body, jde).map(|r| r.t_start);
        assert_eq!(start_of(2_451_545.0), Ok(2_451_545.0));
        assert_eq!(start_of(2_451_576.9), Ok(2_451_545.0));
        assert_eq!(start_of(2_451_577.0), Ok(2_451_577.0));
        assert_eq!(start_of(2_451_640.9), Ok(2_451_609.0));
        assert!(start_of(2_451_544.9).is_err());
        assert!(start_of(2_451_641.0).is_err());
    }

    #[test]
    fn parse_body_rejects_truncated_header() {
        assert_eq!(parse_body(&[0; 5]).err(), Some(FormatError::TooShort(5)));
    }

    #[test]
    fn parse_body_rejects_no_records() {
        assert_eq!(
            parse_body(body_bytes(0, 3)).err(),
            Some(FormatError::NoRecords)
        );
    }

    #[test]
    fn parse_body_rejects_size_mismatch() {
        let bytes = body_bytes(2, 3);
        assert!(matches!(
            parse_body(&bytes[..bytes.len() - 1]),
            Err(FormatError::SizeMismatch { .. })
        ));
    }

    /// 埋め込んだ実データが解析でき、DE440の範囲（1550〜2650年）を覆う
    #[test]
    fn embedded_data_covers_de440_range() {
        let d = de440();
        for body in [&d.emb, &d.moon, &d.sun] {
            assert_eq!(body.t_start, 2_287_184.5);
            assert_eq!(body.t_end, 2_688_976.5);
        }
    }

    /// find_recordが割り算で番号を出す前提: 埋め込んだ実データの全レコードが等間隔で隙間がない
    #[test]
    fn embedded_records_are_evenly_spaced() {
        let d = de440();
        for (body, interval) in [(&d.emb, 16.0), (&d.moon, 4.0), (&d.sun, 16.0)] {
            assert_eq!(body.interval, interval);
            let uneven = (0..body.n_records)
                .map(|i| (i, body.record(i)))
                .find(|(i, rec)| {
                    let expected_start = body.t_start + *i as f64 * interval;
                    (rec.t_start, rec.t_end) != (expected_start, expected_start + interval)
                })
                .map(|(i, rec)| (i, rec.t_start, rec.t_end));
            assert_eq!(uneven, None);
        }
    }

    /// 等間隔でないデータでは、間違ったレコードを黙って返さずに止まる
    #[test]
    #[should_panic(expected = "レコードは等間隔で隙間がない")]
    fn find_record_panics_on_uneven_records() {
        // 1番目のレコードの区間を[2451577, 2451609)から[2451590, 2451609)に変える
        let mut bytes = body_bytes(3, 1).to_vec();
        let at = 8 + 8 * (2 + 3);
        bytes[at..at + 8].copy_from_slice(&2_451_590.0_f64.to_le_bytes());
        let body = parse_body(bytes.leak()).expect("形式は正しい");
        let _ = find_record(&body, 2_451_580.0);
    }
}
