//! 旧暦の日付の型と、新暦との相互変換。

use crate::date;

use super::calc::{LunarMonth, SYNODIC_MONTH, build_lunar_months, find_saku, jde_to_jdn_jst};
use super::error::LunarCalError;

/// 旧暦日付
///
/// 範囲外の日を作れないように、フィールドは非公開にして[`LunarDate::new`]で検証する。
/// その月に実際にある日かどうか（29日の月の30日など）は、天体の計算が要るので
/// [`lunar_to_gregorian`]で確かめる。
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
    /// 旧暦の年月日から[`LunarDate`]を生成する。
    ///
    /// - returns: `Ok(LunarDate)`。月が1〜12でなければ`Err(InvalidMonth)`、
    ///   日が1〜30でなければ`Err(InvalidDay)`。
    pub fn new(year: i32, month: u8, is_leap: bool, day: u8) -> Result<Self, date::DateError> {
        let month_checked = date::Month::new(month)?;
        if !(1..=30).contains(&day) {
            return Err(date::DateError::InvalidDay { year, month, day });
        }
        Ok(Self {
            year,
            month: month_checked,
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
/// - returns: `Ok(LunarDate)`。DE440範囲外は`Err(OutOfRange)`、月未発見は`Err(NotFound)`。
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
    let prev_year = gy.checked_sub(1).ok_or(LunarCalError::YearOutOfRange(gy))?;
    let jd = date.to_julian_date();
    // decimal_dayが整数のときJDは0h UT → JDN = floor(JD + 0.5) = 暦日番号
    let jdn = (jd + 0.5).floor() as i64;

    // gy年を挟む2年分の旧暦月リストをJDE昇順に結合する
    // build_lunar_months(gy-1): 月11(gy-1)〜月10(gy)
    // build_lunar_months(gy)  : 月11(gy)  〜月10(gy+1)
    let mut months_with_year: Vec<(LunarMonth, i32)> = Vec::with_capacity(26);
    for base_year in [prev_year, gy] {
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
/// - returns: `Ok(Date)`。DE440範囲外は`Err(OutOfRange)`、月未発見は`Err(NotFound)`。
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
    let month = u8::from(lunar.month);
    let base_year = if month >= 11 {
        lunar.year
    } else {
        lunar
            .year
            .checked_sub(1)
            .ok_or(LunarCalError::YearOutOfRange(lunar.year))?
    };

    let months = build_lunar_months(base_year)?;
    let idx = months
        .iter()
        .position(|m| m.month == month && m.is_leap == lunar.is_leap)
        .ok_or(LunarCalError::NotFound)?;

    // 月の日数は次の朔の日まで。最後の月（10月）の次の朔はリストにないので求める
    let saku_jde = months[idx].saku_jde;
    let next_saku_jde = match months.get(idx + 1) {
        Some(next) => next.saku_jde,
        None => find_saku(saku_jde + SYNODIC_MONTH)?,
    };
    let saku_jdn = jde_to_jdn_jst(saku_jde);
    let days_in_month = jde_to_jdn_jst(next_saku_jde) - saku_jdn;
    if i64::from(lunar.day) > days_in_month {
        return Err(LunarCalError::InvalidDay {
            year: lunar.year,
            month,
            is_leap: lunar.is_leap,
            day: lunar.day,
        });
    }

    // dayは`LunarDate::new`で1以上と確かめてある
    let target_jdn = saku_jdn + i64::from(lunar.day) - 1;
    // JDN → 0h UTのJD（from_jdが +0.5するので -0.5で渡す）
    let jd = target_jdn as f64 - 0.5;

    date::Date::from_jd(jd).map_err(|_| LunarCalError::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::{Date, DateError};

    fn ld(year: i32, month: u8, is_leap: bool, day: u8) -> LunarDate {
        LunarDate::new(year, month, is_leap, day).unwrap()
    }

    fn jdn(d: &Date) -> i64 {
        (d.to_julian_date() + 0.5).floor() as i64
    }

    #[test]
    fn new_rejects_day_out_of_1_to_30() {
        for day in [0, 31] {
            assert!(matches!(
                LunarDate::new(2026, 1, false, day),
                Err(DateError::InvalidDay { .. })
            ));
        }
    }

    /// 旧暦2024年12月は29日まで（2024-12-31が朔、2025-01-29が翌月の朔）
    #[test]
    fn lunar_to_gregorian_checks_day_of_short_month() {
        assert!(lunar_to_gregorian(&ld(2024, 12, false, 29)).is_ok());
        assert!(matches!(
            lunar_to_gregorian(&ld(2024, 12, false, 30)),
            Err(LunarCalError::InvalidDay { .. })
        ));
    }

    /// 月の最終日は通り、その翌日は拒否する。1年の最後の月（10月）は次の朔をリストの外で求める
    #[test]
    fn lunar_to_gregorian_checks_last_day_of_each_month() {
        for month in 1..=12 {
            let first = lunar_to_gregorian(&ld(2025, month, false, 1)).unwrap();
            let next_first = if month == 12 {
                lunar_to_gregorian(&ld(2026, 1, false, 1))
            } else {
                lunar_to_gregorian(&ld(2025, month + 1, false, 1))
            }
            .unwrap();
            let len = u8::try_from(jdn(&next_first) - jdn(&first)).unwrap();
            // 2025年は閏六月があるので、6月の次の朔は閏6月の朔
            let len = if month == 6 {
                let leap = lunar_to_gregorian(&ld(2025, 6, true, 1)).unwrap();
                u8::try_from(jdn(&leap) - jdn(&first)).unwrap()
            } else {
                len
            };
            assert!(
                lunar_to_gregorian(&ld(2025, month, false, len)).is_ok(),
                "{month}月{len}日"
            );
            if len < 30 {
                assert!(
                    matches!(
                        lunar_to_gregorian(&ld(2025, month, false, len + 1)),
                        Err(LunarCalError::InvalidDay { .. })
                    ),
                    "{month}月{}日",
                    len + 1
                );
            }
        }
    }

    /// 年の端でパニックせず、エラーを返す
    #[test]
    fn extreme_years_return_errors() {
        let min = Date::from_ymd(i32::MIN, 1, 1).unwrap();
        let max = Date::from_ymd(i32::MAX, 12, 31).unwrap();
        assert!(matches!(
            gregorian_to_lunar(&min),
            Err(LunarCalError::YearOutOfRange(_))
        ));
        assert!(gregorian_to_lunar(&max).is_err());
        assert!(matches!(
            lunar_to_gregorian(&ld(i32::MIN, 1, false, 1)),
            Err(LunarCalError::YearOutOfRange(_))
        ));
        assert!(matches!(
            lunar_to_gregorian(&ld(i32::MAX, 11, false, 1)),
            Err(LunarCalError::YearOutOfRange(_))
        ));
    }

    /// 変換できるのは1551-01-01〜2648-12-31。READMEに書いている範囲なので、変わったらREADMEも直す。
    ///
    /// DE440は1550〜2650年を覆うが、ある日の旧暦を決めるには前年と当年の冬至月が要る。
    /// 1550年の日付には1549年の冬至が、2649年の日付には2650年の冬至が要り、どちらも範囲外になる。
    #[test]
    fn supported_range_is_1551_to_2648() {
        let lunar = |y, m, d| gregorian_to_lunar(&Date::from_ymd(y, m, d).unwrap());
        let lunar_back = |y, m, d| {
            let ld = lunar(y, m, d).unwrap();
            lunar_to_gregorian(&ld).unwrap()
        };
        for (y, m, d) in [(1551, 1, 1), (2648, 12, 31)] {
            assert!(lunar(y, m, d).is_ok(), "{y}-{m}-{d}");
            assert_eq!(lunar_back(y, m, d), Date::from_ymd(y, m, d).unwrap());
        }
        for (y, m, d) in [(1550, 12, 31), (2649, 1, 1), (1550, 6, 1), (2650, 6, 1)] {
            assert!(
                matches!(lunar(y, m, d), Err(LunarCalError::OutOfRange(_))),
                "{y}-{m}-{d}"
            );
        }
    }
}
