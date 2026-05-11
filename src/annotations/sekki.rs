use crate::date::Date;
use crate::lunar::{LunarCalError, jde_to_jdn_jst, solar_terms_in_range};

const SEKKI: [&str; 24] = [
    "春分", "清明", "穀雨", "立夏", "小満", "芒種", "夏至", "小暑", "大暑", "立秋", "処暑", "白露",
    "秋分", "寒露", "霜降", "立冬", "小雪", "大雪", "冬至", "小寒", "大寒", "立春", "雨水", "啓蟄",
];

/// `date` に対応する二十四節気名を返す。節気でない日は `Ok(None)`。
///
/// - `date: &Date` — グレゴリオ暦日付
/// - returns: 節気名。節気でない日は `Ok(None)`。DE440 範囲外は `Err(OutOfRange)`。
pub fn sekki(date: &Date) -> Result<Option<&'static str>, LunarCalError> {
    let jde = date.to_julian_date();
    let jdn_target = jde_to_jdn_jst(jde);

    for (term_jde, idx) in solar_terms_in_range(jde - 1.5, jde + 1.5)? {
        if jde_to_jdn_jst(term_jde) == jdn_target {
            return Ok(Some(SEKKI[idx]));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::sekki;
    use crate::date::Date;

    fn date(year: i32, m: u8, day: u8) -> Date {
        Date::from_ymd(year, m, day).unwrap()
    }

    #[test]
    fn test_shunbun_2026() {
        // 2026年春分: 3月20日
        assert_eq!(
            sekki(&date(2026, 3, 20)).unwrap(),
            Some("春分")
        );
        assert_eq!(sekki(&date(2026, 3, 19)).unwrap(), None);
    }

    #[test]
    fn test_toji_2025() {
        // DE440 基準での JST 日付で検証（前後どちらかに冬至が来る）
        let dec21 = sekki(&date(2025, 12, 21)).unwrap();
        let dec22 = sekki(&date(2025, 12, 22)).unwrap();
        assert!(
            dec21 == Some("冬至") || dec22 == Some("冬至"),
            "冬至2025: 12/21={dec21:?}, 12/22={dec22:?}"
        );
    }

    #[test]
    fn test_risshun_2026() {
        // 2026年立春: 2月4日
        assert_eq!(sekki(&date(2026, 2, 4)).unwrap(), Some("立春"));
    }

    #[test]
    fn test_no_sekki() {
        // 節気でない日は None
        assert_eq!(sekki(&date(2026, 4, 1)).unwrap(), None);
    }
}
