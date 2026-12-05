# rekichu

**Japanese** | [English](#english)

日本の旧暦変換・暦注算出ライブラリ（Rust）

---

## 概要

JPL DE440天体暦を用いて日本の旧暦（天保暦）を精密に算出するRustライブラリです。
朔・中気を天文学的に計算し、1551年1月1日〜2648年12月31日の旧暦変換・暦注の算出に対応します。DE440は1550〜2650年を覆いますが、ある日の旧暦を決めるには前後の冬至が要るため、両端の1年ほどは計算できません。

**機能:** 旧暦変換（新暦→旧暦、旧暦→新暦。閏月対応）・二十四節気・六曜・六十干支・二十七宿

**新暦の日付:** 1582-10-15以降はグレゴリオ暦、それより前はユリウス暦として扱います。対応範囲の始まりの1551-01-01もユリウス暦の日付です。改暦で消えた1582-10-05〜14は、存在しない日付としてエラーになります。

---

## インストール

Rust 1.95以上が必要です。

```toml
[dependencies]
rekichu = { git = "https://github.com/Ryo9899/rekichu" }
# 版を固定するときは、コミットを指定します
# rekichu = { git = "https://github.com/Ryo9899/rekichu", rev = "<コミットのハッシュ>" }
```

### DE440のデータについて

初回のビルドで、`build.rs`がDE440の変換済みデータ（約46MB）を[リリース`data-de440-v1`](https://github.com/Ryo9899/rekichu/releases/tag/data-de440-v1)からダウンロードし、SHA-256を確かめてからバイナリに埋め込みます。実行時にファイルを読むことはないので、できた実行ファイルはどこに置いても動きます（その代わり、約46MB大きくなります）。

- **オフラインでビルドするとき**: `de440_emb.bin`、`de440_moon.bin`、`de440_sun.bin`を置いたディレクトリを、環境変数`REKICHU_DATA_DIR`に指定してください。
- **データを自分で作るとき**: JPLの元データから、同じファイルを作れます。

```bash
# JPLのDE440（1550〜2650年、約98MB）をdata/に置く
curl -L -o data/linux_p1550p2650.440 https://ssd.jpl.nasa.gov/ftp/eph/planets/Linux/de440/linux_p1550p2650.440
# data/de440_{emb,moon,sun}.binを生成（リリースのファイルとSHA-256が一致する）
cargo run -p convert-de440 --release
```

---

## 閏月の決め方

天保暦の置閏法に従い、月も中気も日本標準時（JST）の暦日で扱います。月は朔の日から次の朔の前日まで、中気はその瞬間のJSTの日付が属する月に入ります。中気を含まない月を閏月とします。

- 1870〜2072年の閏月は、keisan.site（「新こよみ便利帳」「暦日大鑑」と照合済み）の旧暦カレンダーと一致することを、テストで確かめている年があります。
- 中気を含まない月が2つある年（2033年など）は、先の月を閏月にします。2033年は閏11月になり、日本カレンダー暦文化振興協会の推奨案と同じです。
- 明治の改暦（1873年）より前は、JSTで逆算した値です。当時は京都の時刻で計算していたので、史実と合わない年があります（例: 1851〜1852年は史実では1852年閏2月）。
- 2050年以降は、ΔT（地球の自転の遅れ）の予測値に頼るので、遠い未来ほど不確かになります。

---

## 使い方

```rust
use rekichu::date::Date;
use rekichu::lunar::{LunarDate, gregorian_to_lunar, lunar_to_gregorian};
use rekichu::annotations::annotate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let date = Date::from_ymd(2026, 5, 1)?;

    // 新暦→旧暦
    let lunar = gregorian_to_lunar(&date)?;
    println!("旧暦: {}年{}{}月{}日",
        lunar.year(),
        if lunar.is_leap() { "閏" } else { "" },
        u8::from(lunar.month()),
        lunar.day(),
    );

    // 旧暦→新暦（年、月、閏月か、日）
    let leap = LunarDate::new(2025, 6, true, 1)?;
    let back = lunar_to_gregorian(&leap)?;
    println!("新暦: {}-{}-{}", back.year(), u8::from(back.month()), back.day());

    // 暦注
    let ann = annotate(&date)?;
    println!("干支: {}", ann.eto);
    println!("六曜: {}", ann.rokuyou);
    println!("宿:   {}", ann.shuku);
    if let Some(sekki) = ann.sekki {
        println!("節気: {sekki}");
    }

    Ok(())
}
```

暦注は文字列ではなく型（`Eto`・`Rokuyou`・`Shuku`・`Sekki`）で返ります。どれも`Display`と`name()`で漢字の名前になり、`Rokuyou`と`Sekki`は`match`で分岐できます。

---

## ライセンス

MIT

---

## クレジット

- 天体暦データ: NASA/JPL Solar System Dynamics. Data retrieved on 2026 November 28. [JPL Planetary and Lunar Ephemerides](https://ssd.jpl.nasa.gov/planets/eph_export.html)（DE440）
    - JPLはこのサイトのデータをパブリックドメインとみなしています（[FAQ](https://ssd.jpl.nasa.gov/faq.html)）。
    - 形式を変えただけで、係数の値はJPLのままです。NASA/Caltech/JPLが推奨するものではありません。
- 開発支援: [Claude](https://claude.ai)（Anthropic）による設計・実装補助

---

<a name="english"></a>

# rekichu (English)

A Rust library for Japanese lunisolar calendar conversion and traditional calendar annotations, powered by JPL DE440 ephemeris. Covers **1551-01-01 to 2648-12-31**. DE440 spans 1550–2650, but finding the lunar date of a day needs the winter solstices around it, so about a year at each end is not available.

**Features:** Lunisolar conversion in both directions (with leap months) · Solar terms (二十四節気) · Rokuyou (六曜) · Eto (六十干支) · Shuku (二十七宿)

**Gregorian dates:** dates from 1582-10-15 on are Gregorian, and earlier dates are Julian. The start of the range, 1551-01-01, is a Julian date. The days dropped by the calendar reform (1582-10-05 to 14) are rejected as nonexistent.

## Installation

Requires Rust 1.95 or later.

```toml
[dependencies]
rekichu = { git = "https://github.com/Ryo9899/rekichu" }
# To pin a version, specify a commit
# rekichu = { git = "https://github.com/Ryo9899/rekichu", rev = "<commit hash>" }
```

On the first build, `build.rs` downloads the converted DE440 data (~46 MB) from the [`data-de440-v1` release](https://github.com/Ryo9899/rekichu/releases/tag/data-de440-v1), checks its SHA-256 and embeds it in the binary. Nothing is read at run time, so the resulting executable works anywhere (and is about 46 MB larger).

- **Offline builds:** set `REKICHU_DATA_DIR` to a directory containing `de440_emb.bin`, `de440_moon.bin` and `de440_sun.bin`.
- **Building the data yourself:** the same files can be produced from JPL's original file.

```bash
# Download JPL DE440 (1550–2650, ~98 MB) into data/
curl -L -o data/linux_p1550p2650.440 https://ssd.jpl.nasa.gov/ftp/eph/planets/Linux/de440/linux_p1550p2650.440
# Generate data/de440_{emb,moon,sun}.bin (same SHA-256 as the release files)
cargo run -p convert-de440 --release
```

## Leap months

Following the Tenpō calendar's rule, months and principal solar terms (中気) are counted by calendar day in JST. A month runs from the day of a new moon to the day before the next one, and a 中気 belongs to the month containing its JST date. A month without a 中気 is a leap month. When two months lack a 中気 (e.g. 2033), the first one becomes the leap month, which gives 閏11月 for 2033. Dates before 1873 are computed backwards in JST and can differ from the historical calendar, which used Kyoto time. Dates after 2050 depend on predicted ΔT.

## Usage

```rust
use rekichu::date::Date;
use rekichu::lunar::{LunarDate, gregorian_to_lunar, lunar_to_gregorian};
use rekichu::annotations::annotate;

let date = Date::from_ymd(2026, 5, 1)?;
let lunar = gregorian_to_lunar(&date)?;
// Lunar to Gregorian (year, month, is_leap, day): leap 6th month 1st day of 2025
let back = lunar_to_gregorian(&LunarDate::new(2025, 6, true, 1)?)?;
let ann = annotate(&date)?;
// ann.eto / ann.rokuyou / ann.shuku / ann.sekki
```

The annotations are typed values (`Eto`, `Rokuyou`, `Shuku`, `Sekki`) rather than strings. Each one gives its kanji name through `Display` and `name()`, and `Rokuyou` and `Sekki` can be matched on.

## License

MIT

## Credits

- Ephemeris data: NASA/JPL Solar System Dynamics. Data retrieved on 2026 November 28. [JPL Planetary and Lunar Ephemerides](https://ssd.jpl.nasa.gov/planets/eph_export.html) (DE440). JPL considers the data on its site public domain ([FAQ](https://ssd.jpl.nasa.gov/faq.html)). The data were reformatted only; the coefficients are JPL's values. Use of these data does not imply NASA/Caltech/JPL endorsement.
- Development assisted by [Claude](https://claude.ai) (Anthropic)
