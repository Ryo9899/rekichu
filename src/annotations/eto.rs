//! 六十干支（十干と十二支の組み合わせ）。

/// 十干。要素名は訓読みのかな通りのローマ字（甲=きのえ）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Jikkan {
    /// 甲
    Kinoe,
    /// 乙
    Kinoto,
    /// 丙
    Hinoe,
    /// 丁
    Hinoto,
    /// 戊
    Tsuchinoe,
    /// 己
    Tsuchinoto,
    /// 庚
    Kanoe,
    /// 辛
    Kanoto,
    /// 壬
    Mizunoe,
    /// 癸
    Mizunoto,
}

impl Jikkan {
    const ALL: [Jikkan; 10] = [
        Jikkan::Kinoe,
        Jikkan::Kinoto,
        Jikkan::Hinoe,
        Jikkan::Hinoto,
        Jikkan::Tsuchinoe,
        Jikkan::Tsuchinoto,
        Jikkan::Kanoe,
        Jikkan::Kanoto,
        Jikkan::Mizunoe,
        Jikkan::Mizunoto,
    ];

    /// 漢字の名前（"甲"〜"癸"）を返す。
    pub fn name(self) -> &'static str {
        ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"][self as usize]
    }
}

/// 十二支。要素名は訓読みのかな通りのローマ字（子=ね）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Juunishi {
    /// 子
    Ne,
    /// 丑
    Ushi,
    /// 寅
    Tora,
    /// 卯
    U,
    /// 辰
    Tatsu,
    /// 巳
    Mi,
    /// 午
    Uma,
    /// 未
    Hitsuji,
    /// 申
    Saru,
    /// 酉
    Tori,
    /// 戌
    Inu,
    /// 亥
    I,
}

impl Juunishi {
    const ALL: [Juunishi; 12] = [
        Juunishi::Ne,
        Juunishi::Ushi,
        Juunishi::Tora,
        Juunishi::U,
        Juunishi::Tatsu,
        Juunishi::Mi,
        Juunishi::Uma,
        Juunishi::Hitsuji,
        Juunishi::Saru,
        Juunishi::Tori,
        Juunishi::Inu,
        Juunishi::I,
    ];

    /// 漢字の名前（"子"〜"亥"）を返す。
    pub fn name(self) -> &'static str {
        [
            "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
        ][self as usize]
    }
}

const ETO_NAMES: [&str; 60] = [
    "甲子", "乙丑", "丙寅", "丁卯", "戊辰", "己巳", "庚午", "辛未", "壬申", "癸酉", "甲戌", "乙亥",
    "丙子", "丁丑", "戊寅", "己卯", "庚辰", "辛巳", "壬午", "癸未", "甲申", "乙酉", "丙戌", "丁亥",
    "戊子", "己丑", "庚寅", "辛卯", "壬辰", "癸巳", "甲午", "乙未", "丙申", "丁酉", "戊戌", "己亥",
    "庚子", "辛丑", "壬寅", "癸卯", "甲辰", "乙巳", "丙午", "丁未", "戊申", "己酉", "庚戌", "辛亥",
    "壬子", "癸丑", "甲寅", "乙卯", "丙辰", "丁巳", "戊午", "己未", "庚申", "辛酉", "壬戌", "癸亥",
];

/// 六十干支。十干と十二支の組で、甲子から数えた番号（0〜59）で持つ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Eto(u8);

impl Eto {
    /// 十干を返す。
    pub fn jikkan(self) -> Jikkan {
        Jikkan::ALL[(self.0 % 10) as usize]
    }

    /// 十二支を返す。
    pub fn juunishi(self) -> Juunishi {
        Juunishi::ALL[(self.0 % 12) as usize]
    }

    /// 漢字の名前（"甲子"〜"癸亥"）を返す。
    pub fn name(self) -> &'static str {
        ETO_NAMES[self.0 as usize]
    }
}

impl std::fmt::Display for Eto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

// 甲子を0としたオフセット
const OFFSET: i64 = 49;

/// JDNから日干支（六十干支）を返す。
///
/// - `jdn: i64` — ユリウス通日番号
/// - returns: `(JDN + 49) mod 60`番目の干支。
pub(super) fn eto(jdn: i64) -> Eto {
    Eto((jdn + OFFSET).rem_euclid(60) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 十干と十二支の組み合わせが、60個の名前の表と一致する
    #[test]
    fn jikkan_and_juunishi_match_names() {
        for i in 0..60 {
            let e = Eto(i);
            assert_eq!(
                format!("{}{}", e.jikkan().name(), e.juunishi().name()),
                e.name()
            );
        }
    }
}
