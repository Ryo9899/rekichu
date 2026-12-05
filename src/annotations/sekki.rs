//! 二十四節気。太陽黄経が15°の倍数を通る日を求める。

use crate::date::Date;
use crate::lunar::{LunarCalError, jde_to_jdn_jst, solar_terms_in_range};

/// 二十四節気。要素名は国立天文台の読みのかな通りのローマ字（春分=しゅんぶん）。
///
/// 並びは太陽黄経の順で、春分（0°）から15°ずつ進む。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sekki {
    /// 春分
    Shunbun,
    /// 清明
    Seimei,
    /// 穀雨
    Kokuu,
    /// 立夏
    Rikka,
    /// 小満
    Shouman,
    /// 芒種
    Boushu,
    /// 夏至
    Geshi,
    /// 小暑
    Shousho,
    /// 大暑
    Taisho,
    /// 立秋
    Risshuu,
    /// 処暑
    Shosho,
    /// 白露
    Hakuro,
    /// 秋分
    Shuubun,
    /// 寒露
    Kanro,
    /// 霜降
    Soukou,
    /// 立冬
    Rittou,
    /// 小雪
    Shousetsu,
    /// 大雪
    Taisetsu,
    /// 冬至
    Touji,
    /// 小寒
    Shoukan,
    /// 大寒
    Daikan,
    /// 立春
    Risshun,
    /// 雨水
    Usui,
    /// 啓蟄
    Keichitsu,
}

impl Sekki {
    const ALL: [Sekki; 24] = [
        Sekki::Shunbun,
        Sekki::Seimei,
        Sekki::Kokuu,
        Sekki::Rikka,
        Sekki::Shouman,
        Sekki::Boushu,
        Sekki::Geshi,
        Sekki::Shousho,
        Sekki::Taisho,
        Sekki::Risshuu,
        Sekki::Shosho,
        Sekki::Hakuro,
        Sekki::Shuubun,
        Sekki::Kanro,
        Sekki::Soukou,
        Sekki::Rittou,
        Sekki::Shousetsu,
        Sekki::Taisetsu,
        Sekki::Touji,
        Sekki::Shoukan,
        Sekki::Daikan,
        Sekki::Risshun,
        Sekki::Usui,
        Sekki::Keichitsu,
    ];

    /// 漢字の名前（"春分"〜"啓蟄"）を返す。
    pub fn name(self) -> &'static str {
        [
            "春分", "清明", "穀雨", "立夏", "小満", "芒種", "夏至", "小暑", "大暑", "立秋", "処暑",
            "白露", "秋分", "寒露", "霜降", "立冬", "小雪", "大雪", "冬至", "小寒", "大寒", "立春",
            "雨水", "啓蟄",
        ][self as usize]
    }
}

impl std::fmt::Display for Sekki {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// `date`の二十四節気を返す。節気でない日は`Ok(None)`。
///
/// - `date: &Date` — グレゴリオ暦日付
/// - returns: その日（JST）に太陽黄経が15°の倍数を通る節気。DE440範囲外は`Err(OutOfRange)`。
pub fn sekki(date: &Date) -> Result<Option<Sekki>, LunarCalError> {
    // `to_julian_date`はJST正午のUTユリウス日。±1.5日の探索幅は、ΔT（数分）より十分広い
    let jd = date.to_julian_date();
    let jdn_target = (jd + 0.5).floor() as i64;

    Ok(solar_terms_in_range(jd - 1.5, jd + 1.5)?
        .into_iter()
        .find(|&(term_jde, _)| jde_to_jdn_jst(term_jde) == jdn_target)
        .map(|(_, idx)| Sekki::ALL[idx]))
}

#[cfg(test)]
mod tests {
    use super::{Sekki, sekki};
    use crate::date::Date;

    fn date(year: i32, m: u8, day: u8) -> Date {
        Date::from_ymd(year, m, day).unwrap()
    }

    #[test]
    fn shunbun_2026_is_march_20() {
        // 2026年春分: 3月20日
        assert_eq!(sekki(&date(2026, 3, 20)).unwrap(), Some(Sekki::Shunbun));
        assert_eq!(sekki(&date(2026, 3, 19)).unwrap(), None);
    }

    #[test]
    fn toji_2025_is_december_22_jst() {
        // 2025年冬至: 2025-12-21 15:03 UTC = 12月22日00:03 JST。光行差かΔTが抜けると21日になる
        assert_eq!(sekki(&date(2025, 12, 21)).unwrap(), None);
        assert_eq!(sekki(&date(2025, 12, 22)).unwrap(), Some(Sekki::Touji));
    }

    #[test]
    fn risshun_2026_is_february_4() {
        // 2026年立春: 2月4日
        assert_eq!(sekki(&date(2026, 2, 4)).unwrap(), Some(Sekki::Risshun));
    }

    #[test]
    fn ordinary_day_has_no_sekki() {
        // 節気でない日はNone
        assert_eq!(sekki(&date(2026, 4, 1)).unwrap(), None);
    }
}
