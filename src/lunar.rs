mod calc;
mod convert;
mod error;

pub use convert::{LunarDate, gregorian_to_lunar, lunar_to_gregorian};
pub use error::LunarCalError;

pub(crate) use calc::{jde_to_jdn_jst, solar_terms_in_range};

#[cfg(test)]
mod tests {
    use super::calc::{
        build_lunar_months, chuuki_in_range, find_leap_month, find_saku, find_toji,
        find_toji_month_saku, jde_to_jdn_jst,
    };
    use super::convert::{LunarDate, gregorian_to_lunar, lunar_to_gregorian};
    use super::error::LunarCalError;
    use crate::date;
    use rstest::rstest;

    fn ld(year: i32, month: u8, is_leap: bool, day: u8) -> LunarDate {
        LunarDate::new(year, month, is_leap, day).unwrap()
    }

    // ── 新暦 → 旧暦 ────────────────────────────────────────────────────────

    /// gregorian_to_lunar の期待値テスト（2033年は NAOJ 準拠）
    #[rstest]
    // ── 春節 ──
    #[case(2019,  2,   5, ld(2019,  1, false,  1))]
    #[case(2020,  1,  25, ld(2020,  1, false,  1))]
    #[case(2021,  2,  12, ld(2021,  1, false,  1))]
    #[case(2022,  2,   1, ld(2022,  1, false,  1))]
    #[case(2023,  1,  22, ld(2023,  1, false,  1))]
    #[case(2024,  2,  10, ld(2024,  1, false,  1))]
    #[case(2025,  1,  29, ld(2025,  1, false,  1))]
    #[case(2026,  2,  17, ld(2026,  1, false,  1))]
    // ── 中秋節 ──
    #[case(2019,  9,  13, ld(2019,  8, false, 15))]
    #[case(2020, 10,   1, ld(2020,  8, false, 15))]
    #[case(2021,  9,  21, ld(2021,  8, false, 15))]
    #[case(2022,  9,  10, ld(2022,  8, false, 15))]
    #[case(2023,  9,  29, ld(2023,  8, false, 15))]
    #[case(2024,  9,  17, ld(2024,  8, false, 15))]
    #[case(2025, 10,   6, ld(2025,  8, false, 15))]
    // ── 閏月 1日（網羅・NAOJ または中国暦で確認済み） ──
    #[case(1993,  4,  22, ld(1993,  3, true,   1))] // 閏三月 (1992 HC)
    #[case(1995, 10,  24, ld(1995,  9, true,   1))] // 閏九月
    #[case(1998,  7,  23, ld(1998,  6, true,   1))] // 閏六月
    #[case(2001,  5,  23, ld(2001,  4, true,   1))] // 閏四月 (2000 HC)
    #[case(2004,  3,  21, ld(2004,  2, true,   1))] // 閏二月
    #[case(2006,  8,  24, ld(2006,  7, true,   1))] // 閏七月
    #[case(2009,  6,  23, ld(2009,  5, true,   1))] // 閏五月
    #[case(2012,  5,  21, ld(2012,  4, true,   1))] // 閏四月
    #[case(2014, 10,  24, ld(2014,  9, true,   1))] // 閏九月 (2013 HC)
    #[case(2017,  7,  23, ld(2017,  6, true,   1))] // 閏六月
    #[case(2020,  5,  23, ld(2020,  4, true,   1))] // 閏四月 (2019 HC)
    #[case(2020,  6,  20, ld(2020,  4, true,  29))]
    #[case(2020,  6,  21, ld(2020,  5, false,  1))]
    #[case(2023,  3,  22, ld(2023,  2, true,   1))] // 閏二月
    #[case(2025,  7,  25, ld(2025,  6, true,   1))] // 閏六月 (2024 HC, NAOJ確認)
    #[case(2025,  8,  23, ld(2025,  7, false,  1))] // 七月（閏六月の翌月）
    #[case(2028,  6,  23, ld(2028,  5, true,   1))] // 閏五月
    #[case(2031,  4,  22, ld(2031,  3, true,   1))] // 閏三月 (2030 HC)
    #[case(2036,  7,  23, ld(2036,  6, true,   1))] // 閏六月
    #[case(2039,  6,  22, ld(2039,  5, true,   1))] // 閏五月
    // ── 冬至月・年跨ぎ ──
    #[case(2022, 11,  24, ld(2022, 11, false,  1))]
    #[case(2022, 12,  23, ld(2022, 12, false,  1))]
    #[case(2023,  1,  21, ld(2022, 12, false, 30))]
    #[case(2023,  2,  19, ld(2023,  1, false, 29))]
    #[case(2024,  1,  11, ld(2023, 12, false,  1))]
    #[case(2024, 12,  31, ld(2024, 12, false,  1))]
    #[case(2025,  1,   1, ld(2024, 12, false,  2))]
    // ── 朔がJST深夜の直前（2017-02-26 14:58 UTC = 23:58 JST、金環日食）──
    // 光行差かΔTが抜けると朔が0時を越え、27日が1日になる
    #[case(2017,  2,  26, ld(2017,  2, false,  1))]
    #[case(2017,  2,  27, ld(2017,  2, false,  2))]
    // ── 月中日 ──
    #[case(2019,  2,  19, ld(2019,  1, false, 15))]
    #[case(2023,  2,   5, ld(2023,  1, false, 15))]
    #[case(2024,  2,  24, ld(2024,  1, false, 15))]
    // ── 冬至月境界（NAOJ確認・JST同日ルール検証）──
    // VSOP87D冬至=Dec22 JST、朔=Dec22 JST → 同日 → Dec22朔 = 旧暦11月1日
    #[case(1984, 12,  22, ld(1984, 11, false,  1))]
    #[case(2014, 12,  22, ld(2014, 11, false,  1))]
    #[case(2128, 12,  22, ld(2128, 11, false,  1))]
    #[case(2166, 12,  22, ld(2166, 11, false,  1))]
    // ── 冬至月境界（ALERTパターン: 冬至後1.5日以内に朔があるがJST日不一致 → saku_before が冬至月朔）──
    // 冬至は旧暦11月の末日付近に収まる（月頭の朔が冬至より前）
    #[case(1908, 12,  22, ld(1908, 11, false, 29))]
    #[case(1927, 12,  23, ld(1927, 11, false, 30))]
    #[case(1946, 12,  22, ld(1946, 11, false, 29))]
    #[case(1965, 12,  22, ld(1965, 11, false, 30))]
    #[case(2003, 12,  22, ld(2003, 11, false, 29))]
    #[case(2147, 12,  22, ld(2147, 11, false, 30))]
    #[case(2185, 12,  21, ld(2185, 11, false, 30))]
    // ── 2033年問題（NAOJ 準拠・閏七月なし・閏十一月あり） ──
    #[case(2033,  7,  26, ld(2033,  7, false,  1))]
    #[case(2033,  8,  25, ld(2033,  8, false,  1))]
    #[case(2033,  9,  23, ld(2033,  9, false,  1))]
    #[case(2033, 10,  23, ld(2033, 10, false,  1))]
    #[case(2033, 11,  22, ld(2033, 11, false,  1))]
    #[case(2033, 12,  22, ld(2033, 11, true,   1))]
    #[case(2034,  1,  20, ld(2033, 12, false,  1))]
    #[case(2034,  2,  19, ld(2034,  1, false,  1))]
    #[case(2034,  3,  20, ld(2034,  2, false,  1))]
    fn test_gregorian_to_lunar(
        #[case] year: i32,
        #[case] month: u8,
        #[case] day: u8,
        #[case] expected: LunarDate,
    ) {
        let greg = date::Date::from_ymd(year, month, day).unwrap();
        let result = gregorian_to_lunar(&greg).expect("greg→lunar 失敗");
        assert_eq!(result, expected);
    }

    // ── 旧暦 → 新暦 ────────────────────────────────────────────────────────

    /// lunar_to_gregorian の期待値テスト（2033年は NAOJ 準拠）
    #[rstest]
    // ── 春節 ──
    #[case(ld(2019,  1, false,  1), 2019,  2,   5)]
    #[case(ld(2020,  1, false,  1), 2020,  1,  25)]
    #[case(ld(2021,  1, false,  1), 2021,  2,  12)]
    #[case(ld(2022,  1, false,  1), 2022,  2,   1)]
    #[case(ld(2023,  1, false,  1), 2023,  1,  22)]
    #[case(ld(2024,  1, false,  1), 2024,  2,  10)]
    #[case(ld(2025,  1, false,  1), 2025,  1,  29)]
    #[case(ld(2026,  1, false,  1), 2026,  2,  17)]
    // ── 中秋節 ──
    #[case(ld(2019,  8, false, 15), 2019,  9,  13)]
    #[case(ld(2020,  8, false, 15), 2020, 10,   1)]
    #[case(ld(2021,  8, false, 15), 2021,  9,  21)]
    #[case(ld(2022,  8, false, 15), 2022,  9,  10)]
    #[case(ld(2023,  8, false, 15), 2023,  9,  29)]
    #[case(ld(2024,  8, false, 15), 2024,  9,  17)]
    #[case(ld(2025,  8, false, 15), 2025, 10,   6)]
    // ── 閏月 1日（網羅・NAOJ または中国暦で確認済み） ──
    #[case(ld(1993,  3, true,   1), 1993,  4,  22)] // 閏三月 (1992 HC)
    #[case(ld(1993,  3, true,  10), 1993,  5,   1)]
    #[case(ld(1995,  9, true,   1), 1995, 10,  24)] // 閏九月
    #[case(ld(1998,  6, true,   1), 1998,  7,  23)] // 閏六月
    #[case(ld(2001,  4, true,   1), 2001,  5,  23)] // 閏四月 (2000 HC)
    #[case(ld(2004,  2, true,   1), 2004,  3,  21)] // 閏二月
    #[case(ld(2006,  7, true,   1), 2006,  8,  24)] // 閏七月
    #[case(ld(2009,  5, true,   1), 2009,  6,  23)] // 閏五月
    #[case(ld(2012,  4, true,   1), 2012,  5,  21)] // 閏四月
    #[case(ld(2014,  9, true,   1), 2014, 10,  24)] // 閏九月 (2013 HC)
    #[case(ld(2017,  6, true,   1), 2017,  7,  23)] // 閏六月
    #[case(ld(2020,  4, false,  1), 2020,  4,  23)]
    #[case(ld(2020,  4, true,   1), 2020,  5,  23)] // 閏四月 (2019 HC)
    #[case(ld(2020,  4, true,  29), 2020,  6,  20)]
    #[case(ld(2020,  5, false,  1), 2020,  6,  21)]
    #[case(ld(2023,  2, true,   1), 2023,  3,  22)] // 閏二月
    #[case(ld(2025,  6, true,   1), 2025,  7,  25)] // 閏六月 (2024 HC, NAOJ確認)
    #[case(ld(2025,  7, false,  1), 2025,  8,  23)] // 七月（閏六月の翌月）
    #[case(ld(2028,  5, true,   1), 2028,  6,  23)] // 閏五月
    #[case(ld(2031,  3, true,   1), 2031,  4,  22)] // 閏三月 (2030 HC)
    #[case(ld(2036,  6, true,   1), 2036,  7,  23)] // 閏六月
    #[case(ld(2039,  5, true,   1), 2039,  6,  22)] // 閏五月
    // ── 冬至月・年跨ぎ ──
    #[case(ld(2022, 11, false,  1), 2022, 11,  24)]
    #[case(ld(2022, 12, false,  1), 2022, 12,  23)]
    #[case(ld(2022, 12, false, 10), 2023,  1,   1)]
    #[case(ld(2022, 12, false, 30), 2023,  1,  21)]
    #[case(ld(2023,  1, false, 29), 2023,  2,  19)]
    #[case(ld(2023, 12, false,  1), 2024,  1,  11)]
    #[case(ld(2024, 12, false,  1), 2024, 12,  31)]
    #[case(ld(2024, 12, false,  2), 2025,  1,   1)]
    // ── 月中日 ──
    #[case(ld(2019,  1, false, 15), 2019,  2,  19)]
    #[case(ld(2023,  1, false, 15), 2023,  2,   5)]
    #[case(ld(2024,  1, false, 15), 2024,  2,  24)]
    // ── 冬至月境界（NAOJ確認・JST同日ルール検証）──
    #[case(ld(1984, 11, false,  1), 1984, 12,  22)]
    #[case(ld(2014, 11, false,  1), 2014, 12,  22)]
    #[case(ld(2128, 11, false,  1), 2128, 12,  22)]
    #[case(ld(2166, 11, false,  1), 2166, 12,  22)]
    // ── 冬至月境界（ALERTパターン: 冬至後1.5日以内に朔があるがJST日不一致 → saku_before が冬至月朔）──
    #[case(ld(1908, 11, false, 29), 1908, 12,  22)]
    #[case(ld(1927, 11, false, 30), 1927, 12,  23)]
    #[case(ld(1946, 11, false, 29), 1946, 12,  22)]
    #[case(ld(1965, 11, false, 30), 1965, 12,  22)]
    #[case(ld(2003, 11, false, 29), 2003, 12,  22)]
    #[case(ld(2147, 11, false, 30), 2147, 12,  22)]
    #[case(ld(2185, 11, false, 30), 2185, 12,  21)]
    // ── 2033年問題（NAOJ 準拠・閏七月なし・閏十一月あり） ──
    #[case(ld(2033,  7, false,  1), 2033,  7,  26)]
    #[case(ld(2033,  8, false,  1), 2033,  8,  25)]
    #[case(ld(2033,  9, false,  1), 2033,  9,  23)]
    #[case(ld(2033, 10, false,  1), 2033, 10,  23)]
    #[case(ld(2033, 11, false,  1), 2033, 11,  22)]
    #[case(ld(2033, 11, true,   1), 2033, 12,  22)]
    #[case(ld(2033, 12, false,  1), 2034,  1,  20)]
    #[case(ld(2034,  1, false,  1), 2034,  2,  19)]
    #[case(ld(2034,  2, false,  1), 2034,  3,  20)]
    fn test_lunar_to_gregorian(
        #[case] input: LunarDate,
        #[case] exp_year: i32,
        #[case] exp_month: u8,
        #[case] exp_day: u8,
    ) {
        let result = lunar_to_gregorian(&input).expect("lunar→greg 失敗");
        assert_eq!(result.year, exp_year, "year mismatch");
        assert_eq!(u8::from(result.month), exp_month, "month mismatch");
        assert_eq!(result.day, exp_day, "day mismatch");
    }

    /// 1900〜2100 年の閏月を全列挙（朔の gregorian 日・旧暦を表示）
    #[test]
    #[ignore]
    fn diag_all_leap_months() {
        println!("{:>6}  {:>6}  {:>12}  旧暦", "year", "閏月", "greg(朔)");
        println!("{}", "-".repeat(50));
        for year in 1900..=2100_i32 {
            let months = build_lunar_months(year).unwrap();
            for m in &months {
                if !m.is_leap {
                    continue;
                }
                let jdn = jde_to_jdn_jst(m.saku_jde);
                let date_str = jdn_to_ymd(jdn);
                let g = date::Date::from_jd(jdn as f64 - 0.5).unwrap();
                let lunar_year = gregorian_to_lunar(&g).map(|ld| ld.year).unwrap_or(-1);
                println!(
                    "{:>6}  閏{:>2}月  {:>12}  旧暦{}年閏{}月1日",
                    year, m.month, date_str, lunar_year, m.month
                );
            }
        }
    }

    /// 1552〜2649 年：JST 境界によるハードコード要否を全走査する
    ///
    /// 実行: cargo test -p kernel -- --ignored --nocapture diag_find_hc_1552_to_2649
    #[test]
    #[ignore]
    fn diag_find_hc_1552_to_2649() {
        let existing_hc = [1992_i32, 2000, 2013, 2019, 2024, 2030, 2033];
        let mut new_hc: Vec<(i32, usize)> = Vec::new();

        for year in 1552..=2649_i32 {
            let toji_this = find_toji(year).unwrap();
            let toji_next = find_toji(year + 1).unwrap();
            let saku_this = find_toji_month_saku(toji_this).unwrap();
            let saku_next = find_toji_month_saku(toji_next).unwrap();

            const SYNODIC: f64 = 29.530588861;
            let mut sakus: Vec<f64> = {
                let mut v = Vec::with_capacity(15);
                let mut cur = saku_this;
                for _ in 0..15 {
                    if cur >= saku_next - 1.0 {
                        break;
                    }
                    v.push(cur);
                    cur = find_saku(cur + SYNODIC).unwrap();
                }
                v
            };
            sakus.push(saku_next);

            if sakus.len() < 14 {
                continue; // 平年スキップ
            }

            let chuukis = chuuki_in_range(sakus[0], *sakus.last().unwrap()).unwrap();
            let n = sakus.len();
            let natural = find_leap_month(&sakus).unwrap();

            for i in 0..n - 1 {
                for &c in &chuukis {
                    if c >= sakus[i]
                        && c < sakus[i + 1]
                        && jde_to_jdn_jst(c) == jde_to_jdn_jst(sakus[i + 1])
                        && natural != Some(i)
                    {
                        let month_name = ((9 + i) % 12 + 1) as u8;
                        let is_existing = existing_hc.contains(&year);
                        let tag = if is_existing { "既存HC" } else { "新規HC" };
                        println!(
                            "[{tag}] {year} => Some({i}),  // 閏{month_name}月  \
                             (natural={natural:?})"
                        );
                        if !is_existing {
                            new_hc.push((year, i));
                        }
                    }
                }
            }
        }

        println!("\n--- 新規HCまとめ ---");
        if new_hc.is_empty() {
            println!("  なし");
        } else {
            for (y, i) in &new_hc {
                let m = ((9 + i) % 12 + 1) as u8;
                println!("  {y} => Some({i}),  // 閏{m}月");
            }
        }
    }

    /// 1900〜2200 年：中気と次の朔が同一 JST 日になる全区間を列挙
    #[test]
    #[ignore]
    fn diag_chuuki_same_jst_as_saku() {
        println!(
            "{:>6}  {:>4}  {:>14}  {:>22}  {:>22}  {:>8}  備考",
            "year", "i", "gap_h", "chuuki JST", "next_saku JST", "leap_idx"
        );
        println!("{}", "-".repeat(105));
        for year in 1900..=2200_i32 {
            let toji = find_toji(year).unwrap();
            let saku_this = find_toji_month_saku(toji).unwrap();
            let toji_next = find_toji(year + 1).unwrap();
            let saku_next = find_toji_month_saku(toji_next).unwrap();
            let mut sakus = vec![saku_this];
            let mut cur = saku_this;
            while cur < saku_next {
                let next = find_saku(cur + 29.6).unwrap();
                if next >= saku_next {
                    break;
                }
                sakus.push(next);
                cur = next;
            }
            sakus.push(saku_next);
            if sakus.len() < 14 {
                continue;
            } // 平年はスキップ

            let chuukis = chuuki_in_range(sakus[0], *sakus.last().unwrap()).unwrap();
            let leap_idx = find_leap_month(&sakus).unwrap();

            for i in 0..sakus.len() - 1 {
                for &c in &chuukis {
                    if c >= sakus[i]
                        && c < sakus[i + 1]
                        && jde_to_jdn_jst(c) == jde_to_jdn_jst(sakus[i + 1])
                    {
                        let gap_h = (sakus[i + 1] - c) * 24.0;
                        let cjst = jdn_to_ymd(jde_to_jdn_jst(c));
                        let sjst = jdn_to_ymd(jde_to_jdn_jst(sakus[i + 1]));
                        let note = if Some(i + 1) == leap_idx {
                            "← 翌区間が閏月"
                        } else if Some(i) == leap_idx {
                            "← この区間が閏月"
                        } else {
                            ""
                        };
                        println!(
                            "{:>6}  {:>4}  {:>14.4}h  {:>22}  {:>22}  {:>8?}  {}",
                            year, i, gap_h, cjst, sjst, leap_idx, note
                        );
                    }
                }
            }
        }
    }

    /// 2071年冬至問題の詳細診断
    #[test]
    #[ignore]
    fn diag_year_2071_toji() {
        for year in [2070_i32, 2071] {
            println!("=== build_lunar_months({year}) ===");
            let months = build_lunar_months(year).unwrap();
            for (i, m) in months.iter().enumerate() {
                let jdn = jde_to_jdn_jst(m.saku_jde);
                println!(
                    "  [{i:02}] {}{}月  朔JST={} (JDN={jdn})",
                    if m.is_leap { "閏" } else { "" },
                    m.month,
                    jdn_to_ymd(jdn),
                );
            }
        }
        println!("=== find_toji(2071) ===");
        let toji2071 = find_toji(2071).unwrap();
        let toji_jdn = jde_to_jdn_jst(toji2071);
        println!("  冬至JDE={toji2071:.4}  JST={}", jdn_to_ymd(toji_jdn));
        println!("  find_toji_month_saku result:");
        let saku = find_toji_month_saku(toji2071).unwrap();
        println!(
            "  saku JDE={saku:.4}  JST={}",
            jdn_to_ymd(jde_to_jdn_jst(saku))
        );
        println!("=== gregorian_to_lunar(2071-12-22) ===");
        let g = crate::date::Date::from_ymd(2071, 12, 22).unwrap();
        println!("  {:?}", gregorian_to_lunar(&g));
    }

    /// HC年ごとに DE440 の自然判定が NAOJ 期待値と一致するか検証する診断テスト
    ///
    /// 実行: cargo test -p kernel -- --ignored --nocapture diag_verify_hardcodes
    ///
    /// 各 HC 年について:
    ///   - sakus を HC なしで組み立て `find_leap_month` を呼ぶ
    ///   - 得られた leap_idx を NAOJ 期待値と比較
    ///   - 不一致なら境界の中気・朔の JST 時刻と差を表示
    #[test]
    #[ignore]
    fn diag_verify_hardcodes() {
        // (year, expected_leap_idx, naoj_label)
        let cases: &[(i32, Option<usize>, &str)] = &[
            (1992, Some(5), "閏三月"),
            (2000, Some(6), "閏四月"),
            (2013, Some(11), "閏九月"),
            (2019, Some(6), "閏四月"),
            (2024, Some(8), "閏六月"),
            (2030, Some(5), "閏三月"),
            (2033, Some(1), "閏十一月"),
        ];

        // JDE → "YYYY-MM-DD HH:MM JST"
        let fmt_jst = |jde: f64| -> String {
            let jdn = jde_to_jdn_jst(jde);
            let frac = (jde + 9.0 / 24.0 + 0.5).fract();
            let h = (frac * 24.0) as u32;
            let m = ((frac * 24.0 - h as f64) * 60.0) as u32;
            format!("{} {:02}:{:02} JST", jdn_to_ymd(jdn), h, m)
        };

        println!("\n{}", "=".repeat(80));
        println!("  diag_verify_hardcodes  DE440 自然判定 vs NAOJ 期待値");
        println!("{}\n", "=".repeat(80));

        let mut can_remove: Vec<i32> = Vec::new();
        let mut still_needed: Vec<i32> = Vec::new();

        for &(year, expected, naoj_label) in cases {
            // sakus を HC なしで構築（build_lunar_months と同じロジック）
            let toji_this = find_toji(year).unwrap();
            let toji_next = find_toji(year + 1).unwrap();
            let saku_this = find_toji_month_saku(toji_this).unwrap();
            let saku_next = find_toji_month_saku(toji_next).unwrap();

            const SYNODIC: f64 = 29.530588861;
            let mut sakus: Vec<f64> = {
                let mut v = Vec::with_capacity(15);
                let mut cur = saku_this;
                for _ in 0..15 {
                    if cur >= saku_next - 1.0 {
                        break;
                    }
                    v.push(cur);
                    cur = find_saku(cur + SYNODIC).unwrap();
                }
                v
            };
            sakus.push(saku_next);

            let natural = find_leap_month(&sakus).unwrap();

            let matches = natural == expected;
            let status = if matches {
                "OK  ← HC 不要かも"
            } else {
                "NG  ← HC 必要"
            };

            // leap_idx を月番号へ変換するクロージャ
            let idx_to_month = |idx: usize| -> u8 { ((9 + idx) % 12 + 1) as u8 };

            println!(
                "--- {} 年 (NAOJ: {naoj_label}, 期待 idx={expected:?}) ---",
                year
            );
            println!(
                "  DE440 自然判定: {:?}{}  [{status}]",
                natural,
                natural
                    .map(|i| format!(" = 閏{}月", idx_to_month(i)))
                    .unwrap_or_default(),
            );

            if !matches {
                still_needed.push(year);

                // どの区間が問題かを特定して詳細表示
                let chuukis = chuuki_in_range(sakus[0], *sakus.last().unwrap()).unwrap();
                let n = sakus.len();

                println!("  朔リスト ({} 個):", sakus.len());
                for (i, &s) in sakus.iter().enumerate() {
                    let has_c = chuukis
                        .iter()
                        .any(|&c| c >= s && (i + 1 < sakus.len()) && c < sakus[i + 1]);
                    let marker = if Some(i) == natural {
                        " ← DE440 閏"
                    } else if Some(i) == expected {
                        " ← NAOJ 閏"
                    } else {
                        ""
                    };
                    if i < sakus.len() - 1 {
                        println!("    [{i:02}] 朔 {}  中気あり={}{marker}", fmt_jst(s), has_c,);
                    } else {
                        println!("    [{i:02}] 朔 {} (境界)", fmt_jst(s));
                    }
                }

                // 中気リスト
                println!("  中気リスト ({} 個):", chuukis.len());
                for &c in &chuukis {
                    // どの朔区間に入るか
                    let interval = (0..n - 1).find(|&i| c >= sakus[i] && c < sakus[i + 1]);
                    let in_saku = sakus
                        .iter()
                        .position(|&s| jde_to_jdn_jst(s) == jde_to_jdn_jst(c));
                    println!(
                        "    中気 {}  → 区間[{:?}]{}",
                        fmt_jst(c),
                        interval,
                        if let Some(si) = in_saku {
                            format!("  ★ 朔[{si}]と同日JST (差={:.2}h)", (sakus[si] - c) * 24.0)
                        } else {
                            String::new()
                        }
                    );
                }
            } else {
                can_remove.push(year);
            }
            println!();
        }

        println!("{}", "=".repeat(80));
        println!("  結果サマリ");
        println!("{}", "=".repeat(80));
        println!("  HC 削除可能 : {:?}", can_remove);
        println!("  HC 引き続き必要: {:?}", still_needed);
        println!("{}\n", "=".repeat(80));
    }

    /// 1583〜2647年: 閏月の判定方式（中気の瞬間で比べる / JSTの暦日で比べる）の違いを全走査する
    ///
    /// 実行: cargo test -- --ignored --nocapture diag_compare_leap_rules
    #[test]
    #[ignore]
    fn diag_compare_leap_rules() {
        let hardcoded = |year: i32| match year {
            1992 => Some(5),
            2000 => Some(6),
            2013 => Some(11),
            2019 => Some(6),
            2024 => Some(8),
            2030 => Some(5),
            2033 => Some(1),
            _ => None,
        };
        let idx_to_month = |i: usize| ((9 + i) % 12 + 1) as u8;
        let label = |idx: Option<usize>| {
            idx.map(|i| format!("閏{}月", idx_to_month(i)))
                .unwrap_or_else(|| "なし".into())
        };

        for year in 1583..=2647_i32 {
            let saku_this = find_toji_month_saku(find_toji(year).unwrap()).unwrap();
            let saku_next = find_toji_month_saku(find_toji(year + 1).unwrap()).unwrap();
            let mut sakus = vec![saku_this];
            while let Some(&last) = sakus.last() {
                let next = find_saku(last + 29.530588861).unwrap();
                if next >= saku_next - 1.0 {
                    break;
                }
                sakus.push(next);
            }
            sakus.push(saku_next);
            if sakus.len() < 14 {
                continue; // 平年
            }

            let chuukis = chuuki_in_range(sakus[0], *sakus.last().unwrap()).unwrap();
            let by_instant = find_leap_month(&sakus).unwrap();
            // JSTの暦日: 月iは[朔iの日, 朔i+1の日)の日付をもつ
            let days: Vec<i64> = sakus.iter().map(|&s| jde_to_jdn_jst(s)).collect();
            let without_chuuki: Vec<usize> = (0..sakus.len() - 1)
                .filter(|&i| {
                    !chuukis.iter().any(|&c| {
                        let d = jde_to_jdn_jst(c);
                        d >= days[i] && d < days[i + 1]
                    })
                })
                .collect();
            let by_day = without_chuuki.first().copied();
            let hc = hardcoded(year);

            if by_instant != by_day || hc.is_some() || without_chuuki.len() != 1 {
                println!(
                    "{year}: 瞬間={} 暦日={} 中気のない月={:?} HC={}",
                    label(by_instant),
                    label(by_day),
                    without_chuuki.iter().map(|&i| idx_to_month(i)).collect::<Vec<_>>(),
                    hc.map(|_| label(hc)).unwrap_or_else(|| "-".into()),
                );
            }
        }
    }

    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    // 網羅テスト（1583〜2648 年・DE440 フルカバー範囲）
    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    //
    // 下限 1583: グレゴリオ暦採用（1582-10-15）以降。それ以前は Date::from_jd が
    //   ユリウス暦で返すため、proleptic Gregorian の jdn_to_ymd と10日ずれが生じる。
    // 上限 2648: build_lunar_months(year) は find_toji(year+1) が必要。
    //   find_toji(2650) は Dec 22, 2650 ≈ JDE 2689317 > DE440 終端(2688976.5) を超えるため
    //   year=2649 は使用不可。year=2648 なら find_toji(2649) ≈ JDE 2688943 で安全。
    // 1900〜2200 の検証済み HC7件は引き続き有効。それ以外の JST 境界年は
    // 外部オラクルなしでは正否を確定できないため、ここでは構造整合性のみ検証する。

    /// 各年の月構造プロパティを検証（1583〜2648 年）
    ///
    /// P1〜P5 は 1900〜2200 テストと同一基準。
    #[test]
    fn test_lunar_month_structure_1583_to_2648() {
        let mut errors: Vec<String> = Vec::new();

        for year in 1583..=2648_i32 {
            let months = build_lunar_months(year).expect("build_lunar_months failed");
            let n = months.len();

            if n != 12 && n != 13 {
                errors.push(format!("year {year}: month count {n}"));
                continue;
            }

            let leap_count = months.iter().filter(|m| m.is_leap).count();
            if leap_count > 1 {
                errors.push(format!("year {year}: {leap_count} leap months"));
            }
            if leap_count == 1 && n != 13 {
                errors.push(format!(
                    "year {year}: leap month exists but only {n} months"
                ));
            }

            let non_leap: Vec<u8> = months
                .iter()
                .filter(|m| !m.is_leap)
                .map(|m| m.month)
                .collect();
            let base: Vec<u8> = (11u8..=12).chain(1u8..=10).collect();
            let extended: Vec<u8> = base.iter().copied().chain(std::iter::once(11u8)).collect();
            if non_leap != base && non_leap != extended {
                errors.push(format!("year {year}: non-leap sequence {non_leap:?}"));
            }

            if let Some(pos) = months.iter().position(|m| m.is_leap)
                && (pos == 0 || months[pos - 1].month != months[pos].month)
            {
                let prev = if pos > 0 { months[pos - 1].month } else { 0 };
                errors.push(format!(
                    "year {year}: leap {}月 at pos {pos} but prev month is {prev}",
                    months[pos].month,
                ));
            }

            for i in 0..n - 1 {
                let days =
                    jde_to_jdn_jst(months[i + 1].saku_jde) - jde_to_jdn_jst(months[i].saku_jde);
                if days != 29 && days != 30 {
                    errors.push(format!(
                        "year {year}: {}{}月 has {days} days",
                        if months[i].is_leap { "閏" } else { "" },
                        months[i].month,
                    ));
                }
            }
        }

        assert!(
            errors.is_empty(),
            "{} structure errors:\n{}",
            errors.len(),
            errors.join("\n"),
        );
    }

    /// 朔日の往復一致を検証（1583〜2648 年の全月朔日）
    ///
    /// R1. gregorian_to_lunar(朔日) → day==1 かつ月・閏フラグ一致
    /// R2. lunar_to_gregorian(R1結果) → 元の日付に戻る
    #[test]
    fn test_gregorian_lunar_roundtrip_1583_to_2648() {
        let mut errors: Vec<String> = Vec::new();

        for year in 1583..=2648_i32 {
            let months = build_lunar_months(year).expect("build_lunar_months failed");
            let leap_count = months.iter().filter(|m| m.is_leap).count();
            let is_no_leap_13 = months.len() == 13 && leap_count == 0;

            for (idx, m) in months.iter().enumerate() {
                if is_no_leap_13 && idx == months.len() - 1 {
                    continue;
                }

                let jdn = jde_to_jdn_jst(m.saku_jde);
                let date_str = jdn_to_ymd(jdn);
                let greg = date::Date::from_jd(jdn as f64 - 0.5).unwrap();

                let ld = match gregorian_to_lunar(&greg) {
                    Ok(ld) => ld,
                    // DE440 境界付近（2648年の月が2649年に跨ぐケース）は期待される動作
                    Err(LunarCalError::OutOfRange(_)) => continue,
                    Err(e) => {
                        errors.push(format!("year {year}: {date_str} gregorian_to_lunar={e}"));
                        continue;
                    }
                };
                if ld.day != 1 || u8::from(ld.month) != m.month || ld.is_leap != m.is_leap {
                    errors.push(format!(
                        "year {year}: {date_str} R1: expected {}{}月1日, got {}{}月{}日",
                        if m.is_leap { "閏" } else { "" },
                        m.month,
                        if ld.is_leap { "閏" } else { "" },
                        u8::from(ld.month),
                        ld.day,
                    ));
                    continue;
                }

                match lunar_to_gregorian(&ld) {
                    Ok(back) => {
                        let back_jdn = jde_to_jdn_jst(back.to_julian_date());
                        if back_jdn != jdn {
                            errors.push(format!(
                                "year {year}: {date_str} R2 roundtrip mismatch: got {}",
                                jdn_to_ymd(back_jdn),
                            ));
                        }
                    }
                    Err(LunarCalError::OutOfRange(_)) => continue,
                    Err(e) => {
                        errors.push(format!("year {year}: {date_str} R2 lunar_to_gregorian={e}",))
                    }
                }
            }
        }

        assert!(
            errors.is_empty(),
            "{} roundtrip errors:\n{}",
            errors.len(),
            errors.join("\n"),
        );
    }

    /// 各年の冬至が旧暦11月に含まれることを検証（1583〜2648 年）
    #[test]
    fn test_toji_in_lunar_month_11_1583_to_2648() {
        let mut errors: Vec<String> = Vec::new();

        for year in 1583..=2648_i32 {
            let toji_jde = find_toji(year).expect("find_toji failed");
            let jdn = jde_to_jdn_jst(toji_jde);
            let date_str = jdn_to_ymd(jdn);
            let greg = date::Date::from_jd(jdn as f64 - 0.5).unwrap();

            match gregorian_to_lunar(&greg) {
                Ok(ld) => {
                    if u8::from(ld.month) != 11 || ld.is_leap {
                        errors.push(format!(
                            "year {year}: 冬至 {date_str} → 旧暦{}{}月{}日 (期待: 11月)",
                            if ld.is_leap { "閏" } else { "" },
                            u8::from(ld.month),
                            ld.day,
                        ));
                    }
                }
                Err(e) => errors.push(format!(
                    "year {year}: 冬至 {date_str} gregorian_to_lunar={e}"
                )),
            }
        }

        assert!(
            errors.is_empty(),
            "{} 冬至エラー:\n{}",
            errors.len(),
            errors.join("\n"),
        );
    }

    /// JDN → "YYYY-MM-DD"（グレゴリオ暦）
    fn jdn_to_ymd(jdn: i64) -> String {
        let a = jdn + 32044;
        let b = (4 * a + 3) / 146097;
        let c = a - (b * 146097) / 4;
        let d = (4 * c + 3) / 1461;
        let e = c - (1461 * d) / 4;
        let m = (5 * e + 2) / 153;
        let day = e - (153 * m + 2) / 5 + 1;
        let month = m + 3 - 12 * (m / 10);
        let year = b * 100 + d - 4800 + m / 10;
        format!("{:04}-{:02}-{:02}", year, month, day)
    }
}
