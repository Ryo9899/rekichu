//! 新暦の日付と、ユリウス日・JDEとの変換。
//!
//! 1582-10-15以降はグレゴリオ暦、それより前はユリウス暦として扱う。

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DateError {
    #[error("Julian day must be non-negative")]
    InvalidJulianDay,
    #[error("Month must be between 1 and 12")]
    InvalidMonth,
    #[error("{year}年{month}月{day}日は存在しない日付です")]
    InvalidDay { year: i32, month: u8, day: u8 },
}

/// 日付（新暦）。1582-10-15以降はグレゴリオ暦、それより前はユリウス暦。
///
/// 存在しない日付を作れないように、フィールドは非公開にして[`Date::from_ymd`]で検証する。
/// 比較は年・月・日の順なので、日付の前後と一致する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Date {
    year: i32,
    month: Month,
    day: u8,
}

impl Date {
    // JST正午 = UTC 03:00 = 3/24日
    const JST_NOON_UT: f64 = 3.0 / 24.0;

    /// 年月日から [`Date`] を生成する。
    ///
    /// - `year: i32`  — 年
    /// - `month: u8`  — 月（1〜12）
    /// - `day: u8`    — 日（1〜その月の日数）
    /// - returns: `Ok(Date)`。月が範囲外なら`Err(InvalidMonth)`、存在しない日なら`Err(InvalidDay)`。
    ///   改暦で消えた1582-10-05〜14も`Err(InvalidDay)`。
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        let m = Month::new(month)?;
        let in_gap = year == 1582 && month == 10 && (5..=14).contains(&day);
        if day == 0 || day > days_in_month(year, m) || in_gap {
            return Err(DateError::InvalidDay { year, month, day });
        }
        Ok(Self {
            year,
            month: m,
            day,
        })
    }

    /// 年を返す。
    pub fn year(&self) -> i32 {
        self.year
    }

    /// 月を返す。
    pub fn month(&self) -> Month {
        self.month
    }

    /// 日を返す。
    pub fn day(&self) -> u8 {
        self.day
    }

    /// 曜日を返す。ユリウス通日から求めるので、ユリウス暦の期間でも正しい。
    pub fn weekday(&self) -> Weekday {
        // JDN 0（紀元前4713年1月1日）は月曜日なので、+1すると日曜日が0になる
        let jdn = (self.to_julian_date() + 0.5).floor() as i64;
        Weekday::ALL[(jdn + 1).rem_euclid(7) as usize]
    }

    /// ユリウス日（0h UT基準）から暦日（グレゴリオ／ユリウス暦）に変換する。
    ///
    /// - `jd: f64` — ユリウス日（0.0以上）
    /// - returns: `Ok(Date)`。`jd < 0`なら`Err(InvalidJulianDay)`。
    pub(crate) fn from_jd(mut jd: f64) -> Result<Self, DateError> {
        if jd < 0.0 {
            return Err(DateError::InvalidJulianDay);
        }

        jd += 0.5;
        let z = jd as i64;
        let f = jd - (z as f64);

        let a = if z < 2_299_161 {
            z
        } else {
            let alpha = (((z as f64) - 1_867_216.25) / 36524.25).floor() as i64;
            z + 1 + alpha - (((alpha as f64) / 4.0).floor() as i64)
        };

        let b = a + 1524;
        let c = (((b as f64) - 122.1) / 365.25).floor() as i64;
        let d = (365.25 * (c as f64)).floor() as i64;
        let e = (((b - d) as f64) / 30.6001).floor() as i64;
        let day = (((b - d) as f64) - (30.6001 * (e as f64)).floor() + f) as u8;

        let month = match e {
            14 | 15 => e - 13,
            _ if e < 14 => e - 1,
            _ => return Err(DateError::InvalidMonth),
        };
        let year = match month {
            1 | 2 => c - 4715,
            _ if month > 2 => c - 4716,
            _ => return Err(DateError::InvalidMonth),
        };

        Ok(Self {
            year: year as i32,
            month: (month as u8).try_into()?,
            day,
        })
    }

    /// JST正午（UTC 03:00）基準のユリウス日を返す。
    ///
    /// - returns: ユリウス日（f64）。
    pub(crate) fn to_julian_date(self) -> f64 {
        let month: u8 = self.month.into();
        let decimal_day = self.day as f64 + Self::JST_NOON_UT;
        let (y, m) = if month == 1 || month == 2 {
            // 先にf64にしてから引く（i32::MINでもオーバーフローしない）
            (self.year as f64 - 1.0, (month + 12) as f64)
        } else {
            (self.year as f64, month as f64)
        };

        let a = (y / 100.0).floor();
        let b = match self.cal_type() {
            CalType::Gregorian => 2.0 - a + (a / 4.0).floor(),
            CalType::Julian => 0.0,
        };

        (365.25 * (y + 4716.0)).floor() + (30.6001 * (m + 1.0)).floor() + decimal_day + b - 1524.5
    }

    /// 日付の暦種別を返す（1582-10-15以降はグレゴリオ暦、それより前はユリウス暦）。
    ///
    /// - returns: [`CalType::Gregorian`] または [`CalType::Julian`]。
    fn cal_type(&self) -> CalType {
        let m: u8 = self.month.into();
        if self.year > 1582
            || (self.year == 1582 && m > 10)
            || (self.year == 1582 && m == 10 && self.day >= 15)
        {
            CalType::Gregorian
        } else {
            CalType::Julian
        }
    }
}

/// 閏年かどうかを返す。1582年までユリウス暦（4年ごと）、1583年からグレゴリオ暦（400年ルール）。
///
/// 1582年はどちらの暦でも平年なので、2月を含む年単位で切り替えてよい。
fn is_leap_year(year: i32) -> bool {
    let divisible = |n: i32| year.rem_euclid(n) == 0;
    if year > 1582 {
        divisible(4) && (!divisible(100) || divisible(400))
    } else {
        divisible(4)
    }
}

/// その月の最終日を返す。閏年は[`Date`]と同じく、1582年まではユリウス暦で判定する。
///
/// 1582年10月は31を返すが、改暦で消えた5〜14日は存在しない（[`Date::from_ymd`]が拒否する）。
pub fn days_in_month(year: i32, month: Month) -> u8 {
    match u8::from(month) {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// 暦の種類
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum CalType {
    Gregorian,
    Julian,
}

/// 曜日
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Weekday {
    /// 日曜日から順に並べたもの
    const ALL: [Weekday; 7] = [
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ];

    /// 日曜日を0とした番号（0〜6）を返す。カレンダーの列の位置に使える。
    pub fn days_from_sunday(self) -> u8 {
        self as u8
    }

    /// 1文字の名前（"日"〜"土"）を返す。
    pub fn name(self) -> &'static str {
        ["日", "月", "火", "水", "木", "金", "土"][self as usize]
    }
}

impl std::fmt::Display for Weekday {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// 月
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Month(u8);

impl Month {
    /// 月番号から [`Month`] を生成する。
    ///
    /// - `m: u8` — 月（1〜12）
    /// - returns: `Ok(Month)`。範囲外なら`Err(InvalidMonth)`。
    pub fn new(m: u8) -> Result<Self, DateError> {
        if (1..=12).contains(&m) {
            Ok(Self(m))
        } else {
            Err(DateError::InvalidMonth)
        }
    }
}

impl From<Month> for u8 {
    /// [`Month`] を月番号（1〜12）に変換する。
    fn from(m: Month) -> u8 {
        m.0
    }
}

impl TryFrom<u8> for Month {
    type Error = DateError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Month::new(value)
    }
}

/// ユリウス通日（天体暦のユリウス日）
#[derive(Debug)]
pub(crate) struct JulianDateEphemeris(f64);

impl From<Date> for JulianDateEphemeris {
    fn from(value: Date) -> Self {
        let delta_t = JulianDateEphemeris::delta_t(value.year, value.month.into());
        let jde = delta_t / 86400.0 + value.to_julian_date();
        JulianDateEphemeris(jde)
    }
}

impl JulianDateEphemeris {
    /// 生のJDE値を型に包む（ΔT補正なし）。
    ///
    /// - `jde: f64` — すでにJDE空間にある値
    /// - returns: [`JulianDateEphemeris`]。暦日からの変換には`From<Date>`を使う。
    pub(crate) fn wrap(jde: f64) -> Self {
        Self(jde)
    }

    /// 内部のJDE値を返す。
    ///
    /// - returns: JDE（f64）。
    pub(crate) fn value(&self) -> f64 {
        self.0
    }

    /// J2000.0基準のユリウス世紀数を返す。
    ///
    /// - returns: `(JDE - 2451545.0) / 36525.0`。
    pub(crate) fn julian_cent(&self) -> f64 {
        (self.0 - 2_451_545.0) / 36525.0
    }

    /// ΔT（秒）を返す。月の中央の時点で評価する。
    ///
    /// - `year: i32`  — グレゴリオ暦年
    /// - `month: u8`  — 月（1〜12）
    /// - returns: ΔT（秒）。
    fn delta_t(year: i32, month: u8) -> f64 {
        delta_t_seconds(year as f64 + (month as f64 - 0.5) / 12.0)
    }
}

/// `c[0] + c[1]·t + c[2]·t² + …`を評価する。
fn polynomial(t: f64, c: &[f64]) -> f64 {
    c.iter().rev().fold(0.0, |acc, &k| acc * t + k)
}

/// ΔT = TT − UT（秒）を返す。Espenak & Meeusの多項式近似。
///
/// 係数は<https://eclipse.gsfc.nasa.gov/SEhelp/deltatpoly2004.html>の式を、低い次数から並べたもの。
/// 同ページにある月の永年加速度の補正`c = −0.000012932·(y − 1955)²`はELP-2000/82用なので、適用しない。
/// 2005年以降は予測値で、遠い未来ほど不確かになる（2650年で約36分）。
///
/// - `y: f64` — 年（小数。`年 + (月 − 0.5) / 12`）
/// - returns: ΔT（秒）。
pub(crate) fn delta_t_seconds(y: f64) -> f64 {
    let long_term = |y: f64| -20.0 + 32.0 * ((y - 1820.0) / 100.0).powi(2);
    match y {
        y if y < -500.0 => long_term(y),
        y if y < 500.0 => polynomial(
            y / 100.0,
            &[
                10583.6,
                -1014.41,
                33.78311,
                -5.952_053,
                -0.179_845_2,
                0.022_174_192,
                0.009_031_652_1,
            ],
        ),
        y if y < 1600.0 => polynomial(
            (y - 1000.0) / 100.0,
            &[
                1574.2,
                -556.01,
                71.23472,
                0.319_781,
                -0.850_346_3,
                -0.005_050_998,
                0.008_357_207_3,
            ],
        ),
        y if y < 1700.0 => polynomial(y - 1600.0, &[120.0, -0.9808, -0.01532, 1.0 / 7129.0]),
        y if y < 1800.0 => polynomial(
            y - 1700.0,
            &[8.83, 0.1603, -0.005_928_5, 0.000_133_36, -1.0 / 1_174_000.0],
        ),
        y if y < 1860.0 => polynomial(
            y - 1800.0,
            &[
                13.72,
                -0.332_447,
                0.006_861_2,
                0.004_111_6,
                -0.000_374_36,
                0.000_012_127_2,
                -0.000_000_169_9,
                0.000_000_000_875,
            ],
        ),
        y if y < 1900.0 => polynomial(
            y - 1860.0,
            &[
                7.62,
                0.5737,
                -0.251_754,
                0.016_806_68,
                -0.000_447_362_4,
                1.0 / 233_174.0,
            ],
        ),
        y if y < 1920.0 => polynomial(
            y - 1900.0,
            &[-2.79, 1.494_119, -0.059_893_9, 0.006_196_6, -0.000_197],
        ),
        y if y < 1941.0 => polynomial(y - 1920.0, &[21.20, 0.84493, -0.076_100, 0.002_093_6]),
        y if y < 1961.0 => polynomial(y - 1950.0, &[29.07, 0.407, -1.0 / 233.0, 1.0 / 2547.0]),
        y if y < 1986.0 => polynomial(y - 1975.0, &[45.45, 1.067, -1.0 / 260.0, -1.0 / 718.0]),
        y if y < 2005.0 => polynomial(
            y - 2000.0,
            &[
                63.86,
                0.3345,
                -0.060_374,
                0.001_727_5,
                0.000_651_814,
                0.000_023_735_99,
            ],
        ),
        y if y < 2050.0 => polynomial(y - 2000.0, &[62.92, 0.32217, 0.005_589]),
        y if y < 2150.0 => long_term(y) - 0.5628 * (2150.0 - y),
        y => long_term(y),
    }
}

/// JDE（TT）をUTのユリウス日に変換する。
///
/// - `jde: f64` — JDE（TT）
/// - returns: UTのユリウス日。
pub(crate) fn jde_to_jd_ut(jde: f64) -> f64 {
    // ΔTは年単位でゆっくり変わるので、年の換算はTTとUTを区別しなくてよい
    let y = 2000.0 + (jde - 2_451_545.0) / 365.25;
    jde - delta_t_seconds(y) / 86400.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    /// ΔTの多項式は区間の境目でほぼ連続する（係数の符号の誤りは、境目の飛びとして現れる）
    #[rstest]
    fn delta_t_is_continuous_at_boundaries(
        #[values(
            1600.0, 1700.0, 1800.0, 1860.0, 1900.0, 1920.0, 1941.0, 1961.0, 1986.0, 2005.0, 2050.0,
            2150.0
        )]
        boundary: f64,
    ) {
        let before = delta_t_seconds(boundary - 1e-9);
        let after = delta_t_seconds(boundary);
        assert!(
            (before - after).abs() < 1.0,
            "{boundary}: {before:.3} → {after:.3}"
        );
    }

    /// 2026年のΔTは1分強（予測式なので、実測の約69秒より数秒大きい）
    #[test]
    fn delta_t_2026_is_between_65_and_80_seconds() {
        let dt = delta_t_seconds(2026.5);
        assert!((65.0..80.0).contains(&dt), "{dt}");
    }

    /// Date → JD → Dateの往復変換テスト
    #[rstest]
    #[case(2000, 1, 1)]
    #[case(1999, 1, 1)]
    #[case(1987, 1, 27)]
    #[case(1988, 6, 19)]
    #[case(1900, 1, 1)]
    #[case(1600, 1, 1)]
    #[case(1600, 12, 31)]
    fn julian_date_roundtrip_preserves_date(#[case] year: i32, #[case] month: u8, #[case] day: u8) {
        let d = Date::from_ymd(year, month, day).unwrap();
        let new_d = Date::from_jd(d.to_julian_date()).unwrap();
        assert_eq!(new_d.year(), year);
        assert_eq!(u8::from(new_d.month()), month);
        assert_eq!(new_d.day(), day);
    }

    /// 存在する日付は作れる（閏日・ユリウス暦の閏日・改暦の前後）
    #[rstest]
    #[case(2024, 2, 29)]
    #[case(2000, 2, 29)]
    #[case(1500, 2, 29)] // ユリウス暦では100で割り切れても閏年
    #[case(2025, 12, 31)]
    #[case(1582, 10, 4)]
    #[case(1582, 10, 15)]
    #[case(i32::MIN, 1, 1)]
    fn from_ymd_accepts_valid_day(#[case] year: i32, #[case] month: u8, #[case] day: u8) {
        assert!(Date::from_ymd(year, month, day).is_ok());
    }

    /// 存在しない日付はInvalidDayになる
    #[rstest]
    #[case(2025, 2, 29)]
    #[case(1900, 2, 29)] // グレゴリオ暦の100年ルール
    #[case(2026, 2, 31)]
    #[case(2026, 4, 31)]
    #[case(2026, 1, 0)]
    #[case(2026, 1, 32)]
    #[case(1582, 10, 5)] // 改暦で消えた10日間
    #[case(1582, 10, 14)]
    fn from_ymd_rejects_invalid_day(#[case] year: i32, #[case] month: u8, #[case] day: u8) {
        assert!(matches!(
            Date::from_ymd(year, month, day),
            Err(DateError::InvalidDay { .. })
        ));
    }

    /// `i32::MIN`年の1月でもJDの計算でオーバーフローしない
    #[test]
    fn to_julian_date_does_not_overflow() {
        let d = Date::from_ymd(i32::MIN, 1, 1).unwrap();
        assert!(d.to_julian_date().is_finite());
    }

    /// 曜日。改暦の前後（1582-10-04は木曜、翌日の10-15は金曜）はユリウス暦の期間も含めて確かめる
    #[rstest]
    #[case(2000, 1, 1, Weekday::Saturday)]
    #[case(2026, 11, 29, Weekday::Sunday)]
    #[case(2024, 2, 29, Weekday::Thursday)]
    #[case(1582, 10, 4, Weekday::Thursday)]
    #[case(1582, 10, 15, Weekday::Friday)]
    fn weekday_matches_calendar(
        #[case] year: i32,
        #[case] month: u8,
        #[case] day: u8,
        #[case] expected: Weekday,
    ) {
        assert_eq!(
            Date::from_ymd(year, month, day).unwrap().weekday(),
            expected
        );
    }

    #[test]
    fn weekday_number_and_name() {
        assert_eq!(Weekday::Sunday.days_from_sunday(), 0);
        assert_eq!(Weekday::Saturday.days_from_sunday(), 6);
        assert_eq!(Weekday::Wednesday.to_string(), "水");
    }

    #[rstest]
    #[case(2024, 2, 29)]
    #[case(2025, 2, 28)]
    #[case(1500, 2, 29)]
    #[case(2025, 4, 30)]
    #[case(2025, 12, 31)]
    fn days_in_month_handles_leap_years(
        #[case] year: i32,
        #[case] month: u8,
        #[case] expected: u8,
    ) {
        assert_eq!(days_in_month(year, Month::new(month).unwrap()), expected);
    }

    /// 比較は日付の前後と一致する
    #[test]
    fn date_ordering_follows_calendar() {
        let d = |y, m, d| Date::from_ymd(y, m, d).unwrap();
        assert!(d(2025, 12, 31) < d(2026, 1, 1));
        assert!(d(2026, 1, 31) < d(2026, 2, 1));
        assert!(d(2026, 2, 1) < d(2026, 2, 2));
        assert_eq!(d(2026, 2, 1), d(2026, 2, 1));
    }
}
