use crate::de440;

/// 旧暦計算で発生するエラー
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LunarCalError {
    /// DE440 のカバー範囲外の日付が指定された
    #[error(transparent)]
    OutOfRange(#[from] de440::OutOfRangeError),
    /// 対応する旧暦月が見つからない（通常は起こりえない）
    #[error("対応する旧暦月が見つかりません")]
    NotFound,
}
