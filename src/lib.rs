//! 天保暦の旧暦と暦注を計算するクレート。
//!
//! - [`date`] — 新暦の日付（1582-10-04まではユリウス暦）と曜日
//! - [`lunar`] — 新暦と旧暦の相互変換
//! - [`annotations`] — 六曜・二十七宿・六十干支・二十四節気
//!
//! 太陽と月の位置はJPL DE440から求めるので、対応範囲は1551-01-01〜2648-12-31。

mod angle;
pub mod annotations;
mod calc;
pub mod date;
mod de440;
pub mod lunar;
