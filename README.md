# rekichu

**Japanese** | [English](#english)

日本の旧暦変換・暦注算出ライブラリ（Rust）

---

## 概要

JPL DE440 天体暦を用いて日本の旧暦（天保暦）を精密に算出する Rust ライブラリです。
朔・中気を天文学的に計算し、1550〜2650年の範囲で旧暦変換・暦注の算出に対応します。

**機能:** 旧暦変換（閏月対応）・二十四節気・六曜・六十干支・二十七宿

---

## インストール

> **Note:** `data/` ディレクトリ（DE440 変換済みバイナリ、約 46 MB）を含むため、現在 crates.io への公開はペンディング中です。

```toml
[dependencies]
rekichu = { git = "https://github.com/Ryo9899/rekichu" }
```

初回ビルド前に DE440 バイナリを生成してください：

```bash
# JPLのDE440（1550〜2650年、約98MB）をdata/に置く
curl -L -o data/linux_p1550p2650.440 https://ssd.jpl.nasa.gov/ftp/eph/planets/Linux/de440/linux_p1550p2650.440
# data/de440_{emb,moon,sun}.binを生成
cargo run -p convert-de440 --release
```

---

## 使い方

```rust
use rekichu::date::Date;
use rekichu::lunar::gregorian_to_lunar;
use rekichu::annotations::annotate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let date = Date::from_ymd(2026, 5, 1)?;

    // 旧暦変換
    let lunar = gregorian_to_lunar(&date)?;
    println!("旧暦: {}年{}{}月{}日",
        lunar.year,
        if lunar.is_leap { "閏" } else { "" },
        u8::from(lunar.month),
        lunar.day,
    );

    // 暦注
    let ann = annotate(&date)?;
    println!("干支: {}", ann.eto);
    println!("六曜: {}", ann.rokuyou);
    println!("宿:   {}", ann.shuku);
    if let Some(sekki) = ann.sekki {
        println!("節気: {}", sekki);
    }

    Ok(())
}
```

---

## ライセンス

MIT

---

## クレジット

- 天体暦データ: [JPL DE440](https://ssd.jpl.nasa.gov/planets/eph_export.html)（NASA/JPL・パブリックドメイン）
- 開発支援: [Claude](https://claude.ai)（Anthropic）による設計・実装補助

---

<a name="english"></a>

# rekichu (English)

A Rust library for Japanese lunisolar calendar conversion and traditional calendar annotations, powered by JPL DE440 ephemeris. Covers approximately **1550–2650 CE**.

**Features:** Lunisolar conversion (with leap months) · Solar terms (二十四節気) · Rokuyou (六曜) · Eto (六十干支) · Shuku (二十七宿)

## Installation

> **Note:** The `data/` directory containing converted DE440 binaries (~46 MB) exceeds the crates.io size limit. Publishing to crates.io is pending a build-time download solution.

```toml
[dependencies]
rekichu = { git = "https://github.com/Ryo9899/rekichu" }
```

```bash
# Download JPL DE440 (1550–2650, ~98 MB) into data/
curl -L -o data/linux_p1550p2650.440 https://ssd.jpl.nasa.gov/ftp/eph/planets/Linux/de440/linux_p1550p2650.440
# Generate data/de440_{emb,moon,sun}.bin
cargo run -p convert-de440 --release
```

## Usage

```rust
use rekichu::date::Date;
use rekichu::lunar::gregorian_to_lunar;
use rekichu::annotations::annotate;

let date = Date::from_ymd(2026, 5, 1)?;
let lunar = gregorian_to_lunar(&date)?;
let ann = annotate(&date)?;
// ann.eto / ann.rokuyou / ann.shuku / ann.sekki
```

## License

MIT

## Credits

- Ephemeris data: [JPL DE440](https://ssd.jpl.nasa.gov/planets/eph_export.html) (NASA/JPL, public domain)
- Development assisted by [Claude](https://claude.ai) (Anthropic)
