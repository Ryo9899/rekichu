//! 暦注（六曜・二十七宿・六十干支・二十四節気）を日付から求める。

mod eto;
mod rokuyou;
mod sekki;
mod shuku;

pub use eto::{Eto, Jikkan, Juunishi};
pub use rokuyou::Rokuyou;
pub use sekki::{Sekki, sekki};
pub use shuku::Shuku;

use crate::date::Date;
use crate::lunar::{LunarCalError, gregorian_to_lunar};

/// グレゴリオ暦日の暦注。どれも`name()`か`Display`で漢字の名前になる
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct DayAnnotations {
    /// 六十干支（日干支）
    pub eto: Eto,
    /// 二十七宿（古法）
    pub shuku: Shuku,
    /// 六曜
    pub rokuyou: Rokuyou,
    /// 二十四節気（節気でない日はNone）
    pub sekki: Option<Sekki>,
}

/// グレゴリオ暦日付の暦注を返す。
///
/// - `date: &Date` — グレゴリオ暦日付
/// - returns: 暦注一式。DE440範囲外は`Err(OutOfRange)`。
pub fn annotate(date: &Date) -> Result<DayAnnotations, LunarCalError> {
    let jdn = (date.to_julian_date() + 0.5).floor() as i64;

    let lunar = gregorian_to_lunar(date)?;
    // 閏月でもmonthフィールドはその月番号そのものなので、そのまま使う
    let lm: u8 = lunar.month().into();
    let ld = lunar.day();

    Ok(DayAnnotations {
        eto: eto::eto(jdn),
        shuku: shuku::shuku(lm, ld),
        rokuyou: rokuyou::rokuyou(lm, ld),
        sekki: sekki::sekki(date)?,
    })
}

#[cfg(test)]
mod tests {
    use super::{Jikkan, Juunishi, Rokuyou, annotate};
    use crate::date::Date;

    fn date(year: i32, month: u8, day: u8) -> Date {
        Date::from_ymd(year, month, day).unwrap()
    }

    // ── 六曜 ─────────────────────────────────────────────────────────────────
    // 旧暦 (month + day - 2) % 6 → 先勝/友引/先負/仏滅/大安/赤口

    #[test]
    fn rokuyou_of_month1_day1_is_senshou() {
        // 旧暦1月1日 (1+1-2)%6=0 → 先勝
        // 2023-01-22 = 旧暦2023年1月1日（春節）
        let ann = annotate(&date(2023, 1, 22)).unwrap();
        assert_eq!(ann.rokuyou, Rokuyou::Senshou);
    }

    #[test]
    fn rokuyou_of_month1_day2_is_tomobiki() {
        // 旧暦1月2日 (1+2-2)%6=1 → 友引
        let ann = annotate(&date(2023, 1, 23)).unwrap();
        assert_eq!(ann.rokuyou, Rokuyou::Tomobiki);
    }

    #[test]
    fn rokuyou_restarts_at_new_month() {
        // 旧暦2月1日 (2+1-2)%6=1 → 友引
        // 2023-02-20 = 旧暦2023年2月1日
        let ann = annotate(&date(2023, 2, 20)).unwrap();
        assert_eq!(ann.rokuyou, Rokuyou::Tomobiki);
    }

    // ── 二十七宿 ──────────────────────────────────────────────────────────────
    // 朔の固定テーブル: 1月朔→室, 7月朔→張, 8月朔→角

    #[test]
    fn shuku_of_month1_day1_is_shitsu() {
        // 旧暦1月1日 → 室
        let ann = annotate(&date(2023, 1, 22)).unwrap();
        assert_eq!(ann.shuku.name(), "室");
    }

    #[test]
    fn shuku_advances_by_one_each_day() {
        // 旧暦1月2日 → 壁（室の次）
        let ann = annotate(&date(2023, 1, 23)).unwrap();
        assert_eq!(ann.shuku.name(), "壁");
    }

    #[test]
    fn shuku_of_month8_day1_wraps_to_kaku() {
        // 旧暦8月1日 → 角（インデックス0、折り返しを含むテーブル確認）
        // 2023-09-15 = 旧暦2023年8月1日（2023年は閏二月があるため）
        let ann = annotate(&date(2023, 9, 15)).unwrap();
        assert_eq!(ann.shuku.name(), "角");
    }

    // ── 六十干支 ──────────────────────────────────────────────────────────────
    // JDNベース: (JDN + 49) % 60
    // オフセット49は1969-12-15・2026-04-20が甲子であることで検証済み

    #[test]
    fn eto_of_lunar_new_year_2023_is_kanoe_tatsu() {
        // 2023-01-22: JDN 2459967 → (2459967+49)%60 = 16 → 庚辰
        let ann = annotate(&date(2023, 1, 22)).unwrap();
        assert_eq!(ann.eto.name(), "庚辰");
        assert_eq!(ann.eto.jikkan(), Jikkan::Kanoe);
        assert_eq!(ann.eto.juunishi(), Juunishi::Tatsu);
    }
}
