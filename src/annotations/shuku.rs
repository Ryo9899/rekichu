//! 二十七宿。旧暦の月ごとに朔の宿が決まっていて、1日ごとに1つ進む。

const SHUKU_NAMES: [&str; 27] = [
    "角", "亢", "氐", "房", "心", "尾", "箕", "斗", "女", "虚", "危", "室", "壁", "奎", "婁", "胃",
    "昴", "畢", "觜", "参", "井", "鬼", "柳", "星", "張", "翼", "軫",
];

/// 二十七宿（古法）。
///
/// enumにしないのは、要素に付ける名前が決められないため。音読みのローマ字では
/// 箕・危・鬼（き）や心・参・軫（しん）がぶつかり、読みの定まった資料もない。
/// 漢字の名前は[`Shuku::name`]で得る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shuku(u8);

impl Shuku {
    /// 漢字の名前（"角"〜"軫"）を返す。
    pub fn name(self) -> &'static str {
        SHUKU_NAMES[self.0 as usize]
    }
}

impl std::fmt::Display for Shuku {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// 旧暦月1〜12における朔の宿インデックス（古法固定テーブル）
/// 01→室(11), 02→奎(13), 03→胃(15), 04→畢(17), 05→参(19), 06→鬼(21),
/// 07→張(24), 08→角(0),  09→氐(2),  10→心(4),  11→斗(7),  12→虚(9)
const MONTH_SAKU_SHUKU: [u8; 12] = [11, 13, 15, 17, 19, 21, 24, 0, 2, 4, 7, 9];

/// 旧暦月日から古法二十七宿を返す。
///
/// - `month: u8` — 旧暦月（1〜12）
/// - `day: u8`   — 旧暦日（1〜30）
/// - returns: その月の朔の宿から`day − 1`進めた宿。
pub(super) fn shuku(month: u8, day: u8) -> Shuku {
    let saku = MONTH_SAKU_SHUKU[(month - 1) as usize];
    Shuku((saku + (day - 1)) % 27)
}
