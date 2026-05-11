#[derive(Debug, thiserror::Error)]
pub enum DateError {
    #[error("Julian day must be non-negative")]
    InvalidJulianDay,
    #[error("Month must be between 1 and 12")]
    InvalidMonth,
}

/// 日付（新暦）
#[derive(Debug, Clone, Copy)]
pub struct Date {
    pub year: i32,
    pub month: Month,
    pub day: u8,
}

impl Date {
    // JST正午 = UTC 03:00 = 3/24 日
    const JST_NOON_UT: f64 = 3.0 / 24.0;

    /// グレゴリオ暦の年月日から [`Date`] を生成する。
    ///
    /// - `year: i32`  — 年
    /// - `month: u8`  — 月（1〜12）
    /// - `day: u8`    — 日
    /// - returns: `Ok(Date)`。月が範囲外なら `Err(InvalidMonth)`。
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        Ok(Self {
            year,
            month: Month::new(month)?,
            day,
        })
    }

    /// ユリウス日（0h UT 基準）から暦日（グレゴリオ／ユリウス暦）に変換する。
    ///
    /// - `jd: f64` — ユリウス日（0.0 以上）
    /// - returns: `Ok(Date)`。`jd < 0` なら `Err(InvalidJulianDay)`。
    pub fn from_jd(mut jd: f64) -> Result<Self, DateError> {
        if jd < 0.0 {
            return Err(DateError::InvalidJulianDay);
        }

        jd += 0.5;
        let z = jd as i64;
        let f = jd - (z as f64);

        let a = if z < 2299161 {
            z
        } else {
            let alpha = (((z as f64) - 1867216.25) / 36524.25).floor() as i64;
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

    /// JST 正午（UTC 03:00）基準のユリウス日を返す。
    ///
    /// - returns: ユリウス日（f64）。
    pub(crate) fn to_julian_date(self) -> f64 {
        let month: u8 = self.month.into();
        let decimal_day = self.day as f64 + Self::JST_NOON_UT;
        let (y, m) = if month == 1 || month == 2 {
            ((self.year - 1) as f64, (month + 12) as f64)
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

    /// 日付の暦種別を返す（1582-10-15 以降はグレゴリオ暦、それより前はユリウス暦）。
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

/// 暦の種類
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum CalType {
    Gregorian,
    Julian,
}

/// 月
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Month(u8);

impl Month {
    /// 月番号から [`Month`] を生成する。
    ///
    /// - `m: u8` — 月（1〜12）
    /// - returns: `Ok(Month)`。範囲外なら `Err(InvalidMonth)`。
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
pub struct JulianDateEphemeris(f64);

impl From<Date> for JulianDateEphemeris {
    fn from(value: Date) -> Self {
        let delta_t = JulianDateEphemeris::delta_t(value.year, value.month.into());
        let jde = delta_t / 86400.0 + value.to_julian_date();
        JulianDateEphemeris(jde)
    }
}

impl JulianDateEphemeris {
    /// 生の JDE 値を型に包む（ΔT 補正なし）。
    ///
    /// - `jde: f64` — すでに JDE 空間にある値
    /// - returns: [`JulianDateEphemeris`]。暦日からの変換には `From<Date>` を使う。
    pub fn wrap(jde: f64) -> Self {
        Self(jde)
    }

    /// 内部の JDE 値を返す。
    ///
    /// - returns: JDE（f64）。
    pub fn value(&self) -> f64 {
        self.0
    }

    /// J2000.0 基準のユリウス世紀数を返す。
    ///
    /// - returns: `(JDE - 2451545.0) / 36525.0`。
    pub fn julian_cent(&self) -> f64 {
        (self.0 - 2451545.0) / 36525.0
    }

    /// ΔT（動力学的時刻と UTC の差、秒）を返す。Espenak & Meeus (2009) 多項式近似。
    ///
    /// - `year: i32`  — グレゴリオ暦年
    /// - `month: u8`  — 月（1〜12）
    /// - returns: ΔT（秒）。
    fn delta_t(year: i32, month: u8) -> f64 {
        let y = (year as f64) + ((month as f64) - 0.5) / 12.0;

        if y < -500.0 {
            let u = (y - 1820.0) / 100.0;
            32.0 * u * u - 20.0
        } else if y < 500.0 {
            let u = y / 100.0;
            10583.6
                - u * (1014.41
                    + u * (33.78311
                        + u * (5.952053 - u * (0.1798452 - u * (0.022174192 - u * 0.0090316521)))))
        } else if y < 1600.0 {
            let u = (y - 1000.0) / 100.0;
            1574.2
                - u * (556.01
                    - u * (71.23472
                        + u * (0.319781 - u * (0.8503463 + u * (0.005050998 - u * 0.0083572073)))))
        } else if y < 1700.0 {
            let u = y - 1600.0;
            120.0 - u * (0.9808 + u * (0.01532 - u / 7129.0))
        } else if y < 1800.0 {
            let u = y - 1700.0;
            8.83 + u * (0.1603 - u * (0.0059285 - u * (0.00013336 + u / 1174000.0)))
        } else if y < 1860.0 {
            let u = y - 1800.0;
            13.72
                - u * (0.332447
                    - u * (0.0068612
                        + u * (0.0041116
                            - u * (0.00037436
                                - u * (0.0000121272 + u * (0.0000001699 - u * 0.000000000875))))))
        } else if y < 1900.0 {
            let u = y - 1860.0;
            7.62 + u
                * (0.5737 - u * (0.251754 - u * (0.01680668 - u * (0.0004473624 + u / 233174.0))))
        } else if y < 1920.0 {
            let u = y - 1900.0;
            -2.79 + u * (1.494119 - u * (0.0598939 - u * (0.0061966 + u * 0.000197)))
        } else if y < 1941.0 {
            let u = y - 1920.0;
            21.20 + u * (0.84493 - u * (0.076100 - u * 0.0020936))
        } else if y < 1961.0 {
            let u = y - 1950.0;
            29.07 + u * (0.407 - u * ((1.0 / 233.0) - u / 2547.0))
        } else if y < 1986.0 {
            let u = y - 1975.0;
            45.45 + u * (1.067 - u * ((1.0 / 260.0) + u / 718.0))
        } else if y < 2005.0 {
            let u = y - 2000.0;
            63.86
                + u * (0.3345
                    - u * (0.060374 - u * (0.0017275 + u * (0.000651814 + u * 0.00002373599))))
        } else if y < 2050.0 {
            let u = y - 2000.0;
            62.92 + u * (0.32217 + u * 0.005589)
        } else if y <= 2150.0 {
            let u = (y - 1820.0) / 100.0;
            32.0 * u * u - 20.0 - 0.5628 * (2150.0 - y)
        } else {
            let u = (y - 1820.0) / 100.0;
            32.0 * u * u - 20.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    /// Date → JD → Date の往復変換テスト
    #[rstest]
    #[case(2000, 1, 1)]
    #[case(1999, 1, 1)]
    #[case(1987, 1, 27)]
    #[case(1988, 6, 19)]
    #[case(1900, 1, 1)]
    #[case(1600, 1, 1)]
    #[case(1600, 12, 31)]
    fn test_date_roundtrip(#[case] year: i32, #[case] month: u8, #[case] day: u8) {
        let d = Date::from_ymd(year, month, day).unwrap();
        let new_d = Date::from_jd(d.to_julian_date()).unwrap();
        assert_eq!(new_d.year, year);
        assert_eq!(u8::from(new_d.month), month);
        assert_eq!(new_d.day, day);
    }
}
