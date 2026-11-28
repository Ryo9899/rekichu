//! JPL DE440 を用いた太陽・月の地心黄道経度計算
//!
//! `tools/convert_de440` で生成した `data/de440_*.bin` を起動時に一度だけ読み込み、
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

/// 変換済みバイナリの置き場（コンパイル時に解決）
const DATA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data");


// データ構造

struct Record {
    t_start: f64,
    t_end: f64,
    /// チェビシェフ係数を [x_0..nc, y_0..nc, z_0..nc] の順で格納
    coeffs: Vec<f64>,
}

struct BodyData {
    n_coeffs: usize,
    records: Vec<Record>, // t_start 昇順
}

struct De440 {
    emb: BodyData,
    moon: BodyData,
    sun: BodyData,
}

static DE440: OnceLock<De440> = OnceLock::new();


// ファイル読み込み

/// 変換済みバイナリを読み込んで [`BodyData`] を返す。
///
/// - `path: &str` — バイナリファイルパス
/// - returns: 読み込んだ [`BodyData`]。ファイル欠損・フォーマット不正はパニック。
fn load_body(path: &str) -> BodyData {
    // ファイル読み込み
    let data = std::fs::read(path).unwrap_or_else(|e| {
        panic!(
            "DE440 データ読み込み失敗 ({path}): {e}\n\
            `cargo run -p convert-de440 --release` を実行して変換ファイルを生成してください。"
        )
    });

    // 先頭8byteを読み込み
    // Safety: スライスは定義により正確に4バイト
    let n_records = u32::from_le_bytes(data[0..4].try_into().unwrap()) as usize; // レコード数
    let n_coeffs = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize; // 各成分の係数の数

    // 1レコードのByte数: t_start(8) + t_end(8) + coeffs(n_coeffs * 3成分 * 8)
    let record_bytes = 16 + n_coeffs * 3 * 8;
    assert_eq!(
        data.len(),
        8 + n_records * record_bytes,
        "DE440 バイナリサイズ不正: {path}"
    );

    // レコード読み込み
    // Safety: assert_eq! でバイナリ総サイズを検証済み。各スライスは必ず 8 バイト
    let mut records = Vec::with_capacity(n_records);
    for i in 0..n_records {
        let base = 8 + i * record_bytes;
        let t_start = f64::from_le_bytes(data[base..base + 8].try_into().unwrap());
        let t_end = f64::from_le_bytes(data[base + 8..base + 16].try_into().unwrap());
        let mut coeffs = vec![0.0f64; n_coeffs * 3];
        for (c, coeff) in coeffs.iter_mut().enumerate() {
            let off = base + 16 + c * 8;
            *coeff = f64::from_le_bytes(data[off..off + 8].try_into().unwrap());
        }
        records.push(Record {
            t_start,
            t_end,
            coeffs,
        });
    }
    BodyData { n_coeffs, records }
}

/// 起動時に一度だけ読み込んだ DE440 データへの参照を返す。
///
/// - returns: 静的参照 `&De440`。初回呼び出し時にバイナリを読み込む。
fn de440() -> &'static De440 {
    DE440.get_or_init(|| De440 {
        emb: load_body(&format!("{DATA_DIR}/de440_emb.bin")),
        moon: load_body(&format!("{DATA_DIR}/de440_moon.bin")),
        sun: load_body(&format!("{DATA_DIR}/de440_sun.bin")),
    })
}


// チェビシェフ評価

/// クレンショー法でチェビシェフ多項式 Σ c[k]·T_k(x) を評価する。
///
/// - `c: &[f64]` — チェビシェフ係数
/// - `x: f64`    — 評価点（[-1, 1] に正規化済み）
/// - returns: 多項式の値。
fn chebyshev(c: &[f64], x: f64) -> f64 {
    let n = c.len();
    if n == 0 {
        return 0.0;
    }
    let two_x = 2.0 * x;
    let (mut d1, mut d2) = (0.0_f64, 0.0_f64);
    for i in (1..n).rev() {
        let d0 = c[i] + two_x * d1 - d2;
        d2 = d1;
        d1 = d0;
    }
    c[0] + x * d1 - d2
}

/// JDE を含むレコードを二分探索で返す。
///
/// - `body: &BodyData` — 探索対象の天体データ
/// - `jde: f64`        — 評価する JDE
/// - returns: 対応するレコード。範囲外は `Err(OutOfRangeError)`。
fn find_record(body: &BodyData, jde: f64) -> Result<&Record, OutOfRangeError> {
    let recs = &body.records;
    // Safety: load_body は必ず 1 件以上のレコードを持つ
    let t_start = recs[0].t_start;
    let t_end = recs.last().unwrap().t_end;
    if jde < t_start || jde >= t_end {
        return Err(OutOfRangeError { jde, t_start, t_end });
    }
    let idx = recs.partition_point(|r| r.t_start <= jde).saturating_sub(1);
    Ok(&recs[idx])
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
    let t = (jde - 2451545.0) / 36525.0;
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
        angle::wrap_360(125.044_52 - 1934.136261 * t + t * t * (0.002_070_8 + t / 450_000.0));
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
