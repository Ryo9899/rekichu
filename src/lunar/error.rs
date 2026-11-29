use crate::{calc, de440};

/// 旧暦計算で発生するエラー
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LunarCalError {
    /// DE440 のカバー範囲外の日付が指定された
    #[error(transparent)]
    OutOfRange(#[from] de440::OutOfRangeError),
    /// 年の計算（前年・翌年）が`i32`の範囲を超える
    #[error("{0}年は計算できる範囲外です")]
    YearOutOfRange(i32),
    /// その旧暦月に存在しない日が指定された
    #[error("旧暦{year}年{}{month}月{day}日は存在しません", if *is_leap { "閏" } else { "" })]
    InvalidDay {
        year: i32,
        month: u8,
        is_leap: bool,
        day: u8,
    },
    /// 朔や中気の時刻が求まらなかった
    #[error(transparent)]
    NotConverged(#[from] calc::NotConverged),
    /// 対応する旧暦月が見つからない（通常は起こりえない）
    #[error("対応する旧暦月が見つかりません")]
    NotFound,
}
