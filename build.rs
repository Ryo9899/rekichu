//! DE440の変換済みデータ（`de440_*.bin`）を用意して`OUT_DIR`に置く。`src/de440.rs`が`include_bytes!`で埋め込む。
//!
//! 探す順番:
//! 1. `DOCS_RS`があれば空のファイルを置く（docs.rsはネットにつながらず、計算も実行しない）
//! 2. `REKICHU_DATA_DIR`があれば、そのディレクトリの`.bin`を使う（オフライン環境やCI向け）
//! 3. リポジトリの`data/`に正しい`.bin`があれば、それを使う（手元での開発向け）
//! 4. どれもなければ、GitHubのリリースからダウンロードする
//!
//! どの経路でも、SHA-256が下の値と一致したものだけを使う。

use sha2::{Digest, Sha256};
use std::error::Error;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// 変換済みデータを置いているリリース
const RELEASE_URL: &str = "https://github.com/Ryo9899/rekichu/releases/download/data-de440-v1";

/// (ファイル名, SHA-256)。`cargo run -p convert-de440`の出力と同じ値
const FILES: [(&str, &str); 3] = [
    (
        "de440_emb.bin",
        "9672d050c29d5bd48747e5b7ffed0407845c826a7e7ed5ae2c1ffbcf175a4e34",
    ),
    (
        "de440_moon.bin",
        "5d948762b92245c8ac7386173be4aa1d05376c8a080f27d710ca01054d692487",
    ),
    (
        "de440_sun.bin",
        "5bad5e775c94a5a37287b714e7ea95fd97540783f7b644a3f19525704d76fada",
    ),
];

fn main() -> Result<()> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=REKICHU_DATA_DIR");
    println!("cargo::rerun-if-env-changed=DOCS_RS");

    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").ok_or("OUT_DIR がありません")?);
    let manifest_dir = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR がありません")?,
    );
    let local_dir = manifest_dir.join("data");
    if local_dir.is_dir() {
        println!("cargo::rerun-if-changed={}", local_dir.display());
    }

    if std::env::var_os("DOCS_RS").is_some() {
        return FILES
            .iter()
            .try_for_each(|(name, _)| Ok(fs::write(out_dir.join(name), [])?));
    }

    let user_dir = std::env::var_os("REKICHU_DATA_DIR").map(PathBuf::from);
    FILES
        .iter()
        .try_for_each(|&(name, sha)| prepare(name, sha, &out_dir, user_dir.as_deref(), &local_dir))
}

/// 1ファイルを`out_dir`に用意する。すでに正しいファイルがあれば何もしない。
fn prepare(
    name: &str,
    sha: &str,
    out_dir: &Path,
    user_dir: Option<&Path>,
    local_dir: &Path,
) -> Result<()> {
    let dest = out_dir.join(name);
    if fs::read(&dest).is_ok_and(|bytes| sha256_hex(&bytes) == sha) {
        return Ok(());
    }

    // 利用者がディレクトリを指定したときは、合わなければダウンロードせずに止める
    if let Some(dir) = user_dir {
        let path = dir.join(name);
        let bytes = fs::read(&path)
            .map_err(|e| format!("REKICHU_DATA_DIR の {} を読めません: {e}", path.display()))?;
        return write_verified(&dest, &bytes, sha, &path.display().to_string());
    }

    let local = local_dir.join(name);
    if let Ok(bytes) = fs::read(&local) {
        if sha256_hex(&bytes) == sha {
            return Ok(fs::write(&dest, bytes)?);
        }
        println!(
            "cargo::warning={} のSHA-256が合わないので、リリースからダウンロードします",
            local.display()
        );
    }

    let url = format!("{RELEASE_URL}/{name}");
    let bytes = download(&url).map_err(|e| {
        format!(
            "{url} をダウンロードできません: {e}\n\
             オフラインでビルドするときは、de440_*.bin を置いたディレクトリを\
             REKICHU_DATA_DIR に指定してください"
        )
    })?;
    write_verified(&dest, &bytes, sha, &url)
}

/// SHA-256を確かめてから`dest`に書く。
fn write_verified(dest: &Path, bytes: &[u8], sha: &str, source: &str) -> Result<()> {
    let actual = sha256_hex(bytes);
    if actual != sha {
        return Err(format!("{source} のSHA-256が合いません（期待 {sha}、実際 {actual}）").into());
    }
    Ok(fs::write(dest, bytes)?)
}

fn download(url: &str) -> Result<Vec<u8>> {
    // cargo自身と同じく、OSの証明書ストアで検証する。ureqの既定（同梱のMozillaの証明書）だと、
    // 社内プロキシやセキュリティソフトがTLSを中継する環境でUnknownIssuerになる
    let tls = ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    let agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .build()
        .new_agent();
    let response = agent.get(url).call()?;
    let mut bytes = Vec::new();
    // read_to_vec は既定で10MBまでしか読まないので、上限のないリーダーで読む
    response.into_body().into_reader().read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
