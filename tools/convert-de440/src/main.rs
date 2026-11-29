//! JPL DE440のバイナリを、rekichu用の`de440_*.bin`に変換する。
//!
//! 使い方:
//! ```text
//! cargo run -p convert-de440 --release -- [入力 .440 ファイル] [出力ディレクトリ]
//! ```
//! 省略時は`data/linux_p1550p2650.440`を読み、`data/`に書き出す。
//!
//! 入力: <https://ssd.jpl.nasa.gov/ftp/eph/planets/Linux/de440/linux_p1550p2650.440>
//!
//! # 入力形式（JPLのリトルエンディアン・バイナリ）
//! 固定長レコードの並び。レコード0がヘッダー、レコード1が定数値、レコード2以降が
//! 32日ごとのチェビシェフ係数（先頭2つが区間の開始・終了JDE）。
//!
//! # 出力形式
//! ```text
//! u32 n_records, u32 n_coeffs
//! n_records × { f64 t_start, f64 t_end, f64 coeffs[n_coeffs × 3] }  // [x.., y.., z..]
//! ```
//! JPLの1レコードをサブ区間ごとに1レコードへ分ける。係数はJPLと同じkm単位のまま書き出す。

use std::error::Error;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// ヘッダー内の位置（バイト）。TTL 3×84文字 + CNAM 400×6文字の後に数値が並ぶ。
const OFFSET_SS: usize = 3 * 84 + 400 * 6;
const OFFSET_NCON: usize = OFFSET_SS + 3 * 8;
const OFFSET_AU: usize = OFFSET_NCON + 4;
const OFFSET_EMRAT: usize = OFFSET_AU + 8;
const OFFSET_IPT: usize = OFFSET_EMRAT + 8;
const OFFSET_LPT: usize = OFFSET_IPT + 12 * 3 * 4 + 4; // IPT[12][3]とNUMDEの後
const OFFSET_EXTRA_CNAM: usize = OFFSET_LPT + 3 * 4;

/// 変換対象: (出力ファイル名, IPTの添字)
const BODIES: [(&str, usize); 3] = [
    ("de440_emb.bin", 2),
    ("de440_moon.bin", 9),
    ("de440_sun.bin", 10),
];

/// 係数の配置: (係数の開始位置1始まり, 係数の数, サブ区間の数)
#[derive(Debug, Clone, Copy)]
struct Layout {
    offset: usize,
    n_coeffs: usize,
    n_sub: usize,
}

impl Layout {
    /// このデータが占めるレコード内の最終位置（double単位、1始まり）
    fn end(&self, n_components: usize) -> usize {
        // 存在しないデータはoffsetが0なので、引き算で負にならないようにする
        (self.offset + self.n_coeffs * self.n_sub * n_components).saturating_sub(1)
    }
}

struct Header {
    t_start: f64,
    t_end: f64,
    au: f64,
    emrat: f64,
    ipt: Vec<Layout>,
    /// 1レコードのdoubleの数
    n_doubles: usize,
}

fn read_f64(buf: &[u8], off: usize) -> Result<f64> {
    let bytes = buf
        .get(off..off + 8)
        .ok_or("ファイルが途中で切れています")?;
    Ok(f64::from_le_bytes(bytes.try_into()?))
}

fn read_i32(buf: &[u8], off: usize) -> Result<usize> {
    let bytes = buf
        .get(off..off + 4)
        .ok_or("ファイルが途中で切れています")?;
    Ok(usize::try_from(i32::from_le_bytes(bytes.try_into()?))?)
}

fn read_layout(buf: &[u8], off: usize) -> Result<Layout> {
    Ok(Layout {
        offset: read_i32(buf, off)?,
        n_coeffs: read_i32(buf, off + 4)?,
        n_sub: read_i32(buf, off + 8)?,
    })
}

/// レコード0を読み、係数の配置と1レコードの長さを求める。
fn parse_header(buf: &[u8]) -> Result<Header> {
    let ipt = (0..12)
        .map(|i| read_layout(buf, OFFSET_IPT + i * 12))
        .collect::<Result<Vec<_>>>()?;
    let lpt = read_layout(buf, OFFSET_LPT)?;

    // DE430以降は定数が400個を超え、超過分の名前の後にRPT（月マントル）とTPT（TT−TDB）が続く
    let n_con = read_i32(buf, OFFSET_NCON)?;
    let offset_rpt = OFFSET_EXTRA_CNAM + n_con.saturating_sub(400) * 6;
    let rpt = read_layout(buf, offset_rpt)?;
    let tpt = read_layout(buf, offset_rpt + 12)?;

    // 成分数: 章動は2、TT−TDBは1、それ以外は3
    let n_doubles = ipt
        .iter()
        .enumerate()
        .map(|(i, l)| l.end(if i == 11 { 2 } else { 3 }))
        .chain([lpt.end(3), rpt.end(3), tpt.end(1)])
        .max()
        .ok_or("IPT が空です")?;

    Ok(Header {
        t_start: read_f64(buf, OFFSET_SS)?,
        t_end: read_f64(buf, OFFSET_SS + 8)?,
        au: read_f64(buf, OFFSET_AU)?,
        emrat: read_f64(buf, OFFSET_EMRAT)?,
        ipt,
        n_doubles,
    })
}

/// レコード`i`をdoubleの列として読む。
fn read_record(buf: &[u8], n_doubles: usize, i: usize) -> Result<Vec<f64>> {
    let base = i * n_doubles * 8;
    (0..n_doubles)
        .map(|k| read_f64(buf, base + k * 8))
        .collect()
}

/// データレコードの区間が連続し、ヘッダーの範囲と一致することを確かめる。
fn validate_records(header: &Header, records: &[Vec<f64>]) -> Result<()> {
    let first = records.first().ok_or("データレコードがありません")?;
    let last = records.last().ok_or("データレコードがありません")?;
    if first[0] != header.t_start || last[1] != header.t_end {
        return Err(format!(
            "レコード長の推定が誤っています（範囲 {}〜{}、ヘッダー {}〜{}）",
            first[0], last[1], header.t_start, header.t_end
        )
        .into());
    }
    if let Some(w) = records.windows(2).find(|w| w[0][1] != w[1][0]) {
        return Err(format!("区間が連続していません: {} → {}", w[0][1], w[1][0]).into());
    }
    Ok(())
}

/// 1天体分をrekichuの形式にしてバイト列で返す。
fn convert_body(records: &[Vec<f64>], layout: Layout) -> Result<Vec<u8>> {
    let Layout {
        offset,
        n_coeffs,
        n_sub,
    } = layout;
    let block = n_coeffs * 3;
    let n_out = u32::try_from(records.len() * n_sub)?;

    let body = records.iter().flat_map(|rec| {
        let (t0, t1) = (rec[0], rec[1]);
        let dt = (t1 - t0) / n_sub as f64;
        (0..n_sub).flat_map(move |s| {
            let start = offset - 1 + s * block;
            let times = [t0 + dt * s as f64, t0 + dt * (s + 1) as f64];
            let coeffs = rec[start..start + block].iter().copied();
            times.into_iter().chain(coeffs).flat_map(f64::to_le_bytes)
        })
    });

    Ok(n_out
        .to_le_bytes()
        .into_iter()
        .chain(u32::try_from(n_coeffs)?.to_le_bytes())
        .chain(body)
        .collect())
}

fn run(input: &Path, out_dir: &Path) -> Result<()> {
    let buf = fs::read(input).map_err(|e| format!("{} を読めません: {e}", input.display()))?;
    let header = parse_header(&buf)?;

    let record_bytes = header.n_doubles * 8;
    if buf.len() % record_bytes != 0 {
        return Err(format!(
            "ファイルサイズ {} がレコード長 {record_bytes} の倍数ではありません",
            buf.len()
        )
        .into());
    }
    let records = (2..buf.len() / record_bytes)
        .map(|i| read_record(&buf, header.n_doubles, i))
        .collect::<Result<Vec<_>>>()?;
    validate_records(&header, &records)?;

    println!(
        "DE440: JDE {}〜{}、{} レコード（1 レコード {} 個の double）",
        header.t_start,
        header.t_end,
        records.len(),
        header.n_doubles
    );
    println!("AU = {} km, EMRAT = {}", header.au, header.emrat);

    fs::create_dir_all(out_dir)?;
    BODIES.iter().try_for_each(|&(name, idx)| {
        let layout = header.ipt[idx];
        let bytes = convert_body(&records, layout)?;
        let path = out_dir.join(name);
        let mut w = BufWriter::new(fs::File::create(&path)?);
        w.write_all(&bytes)?;
        w.flush()?;
        println!("{} ({layout:?}, {} bytes)", path.display(), bytes.len());
        Ok(())
    })
}

fn main() -> Result<()> {
    let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let input = args
        .next()
        .unwrap_or_else(|| data_dir.join("linux_p1550p2650.440"));
    let out_dir = args.next().unwrap_or(data_dir);
    run(&input, &out_dir)
}
