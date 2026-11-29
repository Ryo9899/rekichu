use crate::date;

use super::calc::{LunarMonth, build_lunar_months, jde_to_jdn_jst};
use super::error::LunarCalError;

/// 旧暦日付
///
/// 範囲外の日を作れないように、フィールドは非公開にして[`LunarDate::new`]で作る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LunarDate {
    /// 旧暦年（正月が属するグレゴリオ暦年）
    year: i32,
    /// 月番号（1〜12）
    month: date::Month,
    /// 閏月か
    is_leap: bool,
    /// 日（1〜30）
    day: u8,
}

impl LunarDate {
    pub fn new(year: i32, month: u8, is_leap: bool, day: u8) -> Result<Self, date::DateError> {
        Ok(Self {
            year,
            month: date::Month::new(month)?,
            is_leap,
            day,
        })
    }

    /// 旧暦年（正月が属するグレゴリオ暦年）を返す。
    pub fn year(&self) -> i32 {
        self.year
    }

    /// 月番号を返す。
    pub fn month(&self) -> date::Month {
        self.month
    }

    /// 閏月かどうかを返す。
    pub fn is_leap(&self) -> bool {
        self.is_leap
    }

    /// 日（1〜30）を返す。
    pub fn day(&self) -> u8 {
        self.day
    }
}

/// グレゴリオ暦日付を旧暦日付に変換する。
///
/// - `date: &Date` — グレゴリオ暦日付
/// - returns: `Ok(LunarDate)`。DE440 範囲外は `Err(OutOfRange)`、月未発見は `Err(NotFound)`。
///
/// # Examples
///
/// ```
/// use rekichu::date::Date;
/// use rekichu::lunar::gregorian_to_lunar;
///
/// // 2023年1月22日 = 旧暦壬寅年正月朔（春節）
/// let date = Date::from_ymd(2023, 1, 22).unwrap();
/// let lunar = gregorian_to_lunar(&date).unwrap();
/// assert_eq!(u8::from(lunar.month()), 1);
/// assert_eq!(lunar.day(), 1);
/// assert!(!lunar.is_leap());
/// ```
pub fn gregorian_to_lunar(date: &date::Date) -> Result<LunarDate, LunarCalError> {
    let gy = date.year();
    let jd = date.to_julian_date();
    // decimal_day が整数のとき JD は 0h UT → JDN = floor(JD + 0.5) = 暦日番号
    let jdn = (jd + 0.5).floor() as i64;

    // gy 年を挟む 2 年分の旧暦月リストを JDE 昇順に結合する
    // build_lunar_months(gy-1): 月11(gy-1)〜月10(gy)
    // build_lunar_months(gy)  : 月11(gy)  〜月10(gy+1)
    let mut months_with_year: Vec<(LunarMonth, i32)> = Vec::with_capacity(26);
    for base_year in [gy - 1, gy] {
        for m in build_lunar_months(base_year)? {
            let lunar_year = if m.month >= 11 {
                base_year
            } else {
                base_year + 1
            };
            months_with_year.push((m, lunar_year));
        }
    }

    let n = months_with_year.len();
    for i in 0..n {
        let entry = &months_with_year[i];
        let saku_jdn = jde_to_jdn_jst(entry.0.saku_jde);
        let next_jdn = if i + 1 < n {
            jde_to_jdn_jst(months_with_year[i + 1].0.saku_jde)
        } else {
            i64::MAX
        };

        if jdn >= saku_jdn && jdn < next_jdn {
            let (m, lunar_year) = (&entry.0, entry.1);
            let day = (jdn - saku_jdn + 1) as u8;
            return Ok(LunarDate {
                year: lunar_year,
                month: date::Month::new(m.month).expect("LunarMonth.month は常に 1-12"),
                is_leap: m.is_leap,
                day,
            });
        }
    }
    Err(LunarCalError::NotFound)
}

/// 旧暦日付をグレゴリオ暦日付に変換する。
///
/// - `lunar: &LunarDate` — 旧暦日付
/// - returns: `Ok(Date)`。DE440 範囲外は `Err(OutOfRange)`、月未発見は `Err(NotFound)`。
///
/// # Examples
///
/// ```
/// use rekichu::lunar::{lunar_to_gregorian, LunarDate};
///
/// // 旧暦2023年正月朔日 = 2023年1月22日（春節）
/// let lunar = LunarDate::new(2023, 1, false, 1).unwrap();
/// let date = lunar_to_gregorian(&lunar).unwrap();
/// assert_eq!(date.year(), 2023);
/// assert_eq!(u8::from(date.month()), 1);
/// assert_eq!(date.day(), 22);
/// ```
pub fn lunar_to_gregorian(lunar: &LunarDate) -> Result<date::Date, LunarCalError> {
    let base_year = if u8::from(lunar.month) >= 11 {
        lunar.year
    } else {
        lunar.year - 1
    };

    let months = build_lunar_months(base_year)?;
    let found = months
        .iter()
        .find(|m| m.month == u8::from(lunar.month) && m.is_leap == lunar.is_leap)
        .ok_or(LunarCalError::NotFound)?;

    let saku_jdn = jde_to_jdn_jst(found.saku_jde);
    let target_jdn = saku_jdn + (lunar.day - 1) as i64;
    // JDN → 0h UT の JD（from_jd が +0.5 するので -0.5 で渡す）
    let jd = target_jdn as f64 - 0.5;

    date::Date::from_jd(jd).map_err(|_| LunarCalError::NotFound)
}
