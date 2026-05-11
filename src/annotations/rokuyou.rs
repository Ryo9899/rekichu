const ROKUYOU_NAMES: [&str; 6] = ["先勝", "友引", "先負", "仏滅", "大安", "赤口"];

/// 旧暦月日から六曜を返す。
///
/// - `month: u8` — 旧暦月（1〜12）
/// - `day: u8`   — 旧暦日（1〜30）
/// - returns: 六曜名（"先勝"〜"赤口"）。
pub(super) fn rokuyou(month: u8, day: u8) -> &'static str {
    let idx = (month as usize + day as usize - 2).rem_euclid(6);
    ROKUYOU_NAMES[idx]
}
