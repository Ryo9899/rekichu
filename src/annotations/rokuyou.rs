//! 六曜。旧暦の月と日から決まる。

/// 六曜。要素名は国語の読みのかな通りのローマ字（先勝=せんしょう）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rokuyou {
    /// 先勝
    Senshou,
    /// 友引
    Tomobiki,
    /// 先負
    Senpu,
    /// 仏滅
    Butsumetsu,
    /// 大安
    Taian,
    /// 赤口
    Shakkou,
}

impl Rokuyou {
    const ALL: [Rokuyou; 6] = [
        Rokuyou::Senshou,
        Rokuyou::Tomobiki,
        Rokuyou::Senpu,
        Rokuyou::Butsumetsu,
        Rokuyou::Taian,
        Rokuyou::Shakkou,
    ];

    /// 漢字の名前（"先勝"〜"赤口"）を返す。
    pub fn name(self) -> &'static str {
        ["先勝", "友引", "先負", "仏滅", "大安", "赤口"][self as usize]
    }
}

impl std::fmt::Display for Rokuyou {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// 旧暦月日から六曜を返す。
///
/// - `month: u8` — 旧暦月（1〜12）
/// - `day: u8`   — 旧暦日（1〜30）
/// - returns: `(月 + 日 − 2) mod 6`番目の六曜（旧暦1月1日が先勝）。
pub(super) fn rokuyou(month: u8, day: u8) -> Rokuyou {
    Rokuyou::ALL[(month as usize + day as usize - 2) % 6]
}
