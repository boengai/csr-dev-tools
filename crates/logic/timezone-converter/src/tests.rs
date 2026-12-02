//! Every case of `src/utils/timezone-converter.spec.ts`, and the rest of what
//! the Tool's helpers do.

mod fake;
mod javascript;

use fake::{Fake, utc_fields};

use crate::{
    DEFAULT_TARGETS, INVALID, Local, build_index, city_of, compute, convert, format_now,
    initial_targets, parse_date_time, parse_offset_to_minutes, search, zone_list,
};

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|&id| id.to_owned()).collect()
}

// A noon of the winter and the summer, to read a zone's offset in each.
const JAN_15_2024_NOON: i64 = 1_705_320_000_000;
const JUL_15_2024_NOON: i64 = 1_721_044_800_000;

mod time_zone_list {
    use super::*;

    // `getTimezoneList` › "returns an array of strings".
    #[test]
    fn it_returns_the_zones_it_is_given() {
        let list = zone_list(ids(&["Asia/Tokyo", "UTC"]));
        assert_eq!(list, ids(&["Asia/Tokyo", "UTC"]));
    }

    // › "contains well-known timezones": UTC is added where the browser
    // leaves it out.
    #[test]
    fn it_has_utc_though_the_browser_may_leave_it_out() {
        let list = zone_list(ids(&["America/New_York", "Europe/London", "Asia/Tokyo"]));
        for zone in ["America/New_York", "Europe/London", "Asia/Tokyo", "UTC"] {
            assert!(list.contains(&zone.to_owned()), "{zone}");
        }
    }

    #[test]
    fn it_does_not_add_utc_twice() {
        let list = zone_list(ids(&["UTC", "Asia/Tokyo"]));
        assert_eq!(list.iter().filter(|zone| *zone == "UTC").count(), 1);
    }

    // › "is sorted alphabetically".
    #[test]
    fn it_is_sorted_alphabetically() {
        let list = zone_list(ids(&["Europe/London", "Asia/Tokyo", "America/New_York"]));
        let mut sorted = list.clone();
        sorted.sort();
        assert_eq!(list, sorted);
        assert_eq!(list.first().map(String::as_str), Some("America/New_York"));
        assert_eq!(list.last().map(String::as_str), Some("UTC"));
    }
}

mod index {
    use super::*;

    fn zones() -> Vec<String> {
        ids(&[
            "America/New_York",
            "Asia/Kolkata",
            "Asia/Tokyo",
            "Europe/London",
            "UTC",
        ])
    }

    fn built() -> Vec<crate::Entry> {
        build_index(zone_list(zones()), JAN_15_2024_NOON, &Fake)
    }

    // `buildTimezoneIndex` › "returns an array of TimezoneEntry objects".
    #[test]
    fn it_has_an_entry_for_each_zone() {
        assert_eq!(built().len(), 5);
    }

    // › "each entry has all required fields".
    #[test]
    fn an_entry_holds_what_the_zone_is_called() {
        let index = built();
        let new_york = index.iter().find(|e| e.id == "America/New_York").unwrap();
        assert_eq!(new_york.abbreviation, "GMT-5");
        assert_eq!(new_york.offset, "GMT-05:00");
        assert_eq!(new_york.offset_minutes, -300);
        assert_eq!(new_york.label, "New York (GMT-5, GMT-05:00)");
        assert_eq!(
            new_york.search_tokens,
            ["america", "new", "york", "gmt-5", "gmt-05:00"]
        );
    }

    // › "UTC entry has offsetMinutes 0".
    #[test]
    fn utc_is_at_zero() {
        let index = built();
        let utc = index.iter().find(|e| e.id == "UTC").unwrap();
        assert_eq!(utc.offset_minutes, 0);
        assert_eq!(utc.offset, "GMT");
    }

    // › "America/New_York has city "New York" and region "America"".
    #[test]
    fn a_city_has_its_underscores_as_spaces_and_a_region() {
        let index = built();
        let ny = index.iter().find(|e| e.id == "America/New_York").unwrap();
        assert_eq!(
            (ny.city.as_str(), ny.region.as_str()),
            ("New York", "America")
        );
        let utc = index.iter().find(|e| e.id == "UTC").unwrap();
        assert_eq!((utc.city.as_str(), utc.region.as_str()), ("UTC", "UTC"));
    }

    // The index runs from the west to the east, and zones at one offset keep
    // the order they were given (a stable sort).
    #[test]
    fn it_is_ordered_by_offset_and_then_as_given() {
        let index = build_index(
            zone_list(ids(&[
                "Asia/Tokyo",
                "Europe/London",
                "UTC",
                "America/New_York",
            ])),
            JAN_15_2024_NOON,
            &Fake,
        );
        let order: Vec<&str> = index.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(
            order,
            ["America/New_York", "Europe/London", "UTC", "Asia/Tokyo"]
        );
    }

    // The offset a zone has depends on the moment: summer time is an hour on.
    #[test]
    fn it_names_the_zones_as_the_given_moment_does() {
        let summer = build_index(zones(), JUL_15_2024_NOON, &Fake);
        let ny = summer.iter().find(|e| e.id == "America/New_York").unwrap();
        assert_eq!(ny.offset_minutes, -240);
    }
}

mod searching {
    use super::*;

    fn index() -> Vec<crate::Entry> {
        let zones = ids(&["America/New_York", "Asia/Tokyo", "Asia/Kolkata", "UTC"]);
        build_index(zone_list(zones), JAN_15_2024_NOON, &Fake)
    }

    // `searchTimezones` › "search "tokyo" returns entries containing Asia/Tokyo".
    #[test]
    fn a_city_is_found() {
        let index = index();
        assert!(search("tokyo", &index).iter().any(|e| e.id == "Asia/Tokyo"));
    }

    // › "search "new york" returns America/New_York".
    #[test]
    fn two_words_are_each_looked_for() {
        let index = index();
        assert!(
            search("new york", &index)
                .iter()
                .any(|e| e.id == "America/New_York")
        );
        assert_eq!(search("york tokyo", &index), Vec::<&crate::Entry>::new());
    }

    // › "search for timezone abbreviation returns matching entries".
    #[test]
    fn an_offset_is_found_in_its_tokens() {
        let index = index();
        let found = search("gmt+09", &index);
        assert_ne!(found.len(), 0);
        for entry in found {
            assert!(
                entry
                    .search_tokens
                    .iter()
                    .any(|token| token.contains("gmt+09"))
            );
        }
    }

    // › "empty search returns full index".
    #[test]
    fn a_blank_search_finds_everything() {
        let index = index();
        assert_eq!(search("", &index).len(), index.len());
        assert_eq!(search("  \t ", &index).len(), index.len());
    }

    // › "non-matching search returns empty array".
    #[test]
    fn a_word_nothing_has_finds_nothing() {
        assert_eq!(
            search("zzzzzznonexistent", &index()),
            Vec::<&crate::Entry>::new()
        );
    }

    #[test]
    fn case_does_not_matter_and_a_part_of_a_word_is_enough() {
        let index = index();
        assert!(search("TOKY", &index).iter().any(|e| e.id == "Asia/Tokyo"));
        assert!(
            search("  kolk  ", &index)
                .iter()
                .any(|e| e.id == "Asia/Kolkata")
        );
    }

    // The region and the abbreviation are tokens too.
    #[test]
    fn the_region_and_the_abbreviation_are_searched() {
        let index = index();
        assert_eq!(search("asia", &index).len(), 2);
        assert_eq!(search("gmt-5", &index).len(), 1);
    }
}

mod converting {
    use super::*;

    // `convertTimezone` › "converts a known UTC date to Asia/Tokyo (UTC+9)".
    #[test]
    fn a_utc_moment_is_nine_hours_on_in_tokyo() {
        let ms = utc_ms(2024, 1, 15, 12, 0);
        let result = convert(ms, "Asia/Tokyo", &Fake).unwrap();
        assert_eq!(result.date, "2024-01-15");
        assert_eq!(result.time, "21:00:00");
        assert!(["JST", "GMT+9"].contains(&result.abbreviation.as_str()));
        assert_eq!(result.timezone, "Asia/Tokyo");
    }

    // › "result has correct date, time, abbreviation, offset fields".
    #[test]
    fn the_date_and_the_time_are_written_in_full() {
        let result = convert(utc_ms(2024, 7, 15, 12, 0), "America/New_York", &Fake).unwrap();
        assert_eq!(result.date, "2024-07-15");
        assert_eq!(result.time, "08:00:00");
        assert_eq!(result.offset, "GMT-04:00");
        assert_eq!(result.abbreviation, "GMT-4");
    }

    // › "handles DST — summer vs winter for America/New_York".
    #[test]
    fn summer_time_is_an_hour_on_from_winter_time() {
        let winter = convert(utc_ms(2024, 1, 15, 17, 0), "America/New_York", &Fake).unwrap();
        assert_eq!(winter.time, "12:00:00");
        let summer = convert(utc_ms(2024, 7, 15, 16, 0), "America/New_York", &Fake).unwrap();
        assert_eq!(summer.time, "12:00:00");
    }

    // A day goes back where the zone is behind, and the month and the year go
    // with it.
    #[test]
    fn the_date_follows_the_zone_across_midnight() {
        let ms = utc_ms(2024, 1, 1, 2, 30);
        let result = convert(ms, "America/New_York", &Fake).unwrap();
        assert_eq!(
            (result.date.as_str(), result.time.as_str()),
            ("2023-12-31", "21:30:00")
        );
        let half = convert(ms, "Asia/Kolkata", &Fake).unwrap();
        assert_eq!(
            (half.date.as_str(), half.time.as_str()),
            ("2024-01-01", "08:00:00")
        );
    }

    #[test]
    fn a_zone_the_browser_does_not_know_is_an_error() {
        assert_eq!(
            convert(0, "Mars/Olympus", &Fake),
            Err("Invalid time zone specified: Mars/Olympus".to_owned())
        );
    }
}

fn utc_ms(year: u32, month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    let local = Local {
        year,
        month,
        day,
        hour,
        minute,
        second: 0,
    };
    fake::ms_of(local)
}

mod offsets {
    use super::*;

    // `parseOffsetToMinutes` › ""GMT" → 0", ""GMT+05:30" → 330",
    // ""GMT-08:00" → -480" and ""GMT+00:00" → 0".
    #[test]
    fn an_offset_is_read_in_minutes() {
        assert_eq!(parse_offset_to_minutes("GMT"), 0);
        assert_eq!(parse_offset_to_minutes("GMT+05:30"), 330);
        assert_eq!(parse_offset_to_minutes("GMT-08:00"), -480);
        assert_eq!(parse_offset_to_minutes("GMT+00:00"), 0);
    }

    #[test]
    fn utc_is_read_as_gmt_is() {
        assert_eq!(parse_offset_to_minutes("UTC"), 0);
        assert_eq!(parse_offset_to_minutes("UTC+01:00"), 60);
        assert_eq!(parse_offset_to_minutes("UTC-01:15"), -75);
    }

    // Text that is not an offset, and one with seconds (the browser gives
    // them for a zone before it kept a standard time), is 0.
    #[test]
    fn anything_else_is_zero() {
        for text in [
            "",
            "EST",
            "GMT+5",
            "GMT+05",
            "GMT+05:3",
            "GMT+0530",
            "GMT 05:30",
            "GMT+05:30:00",
            "GMT+5:30",
            "gmt+05:30",
            "GMT+aa:bb",
            "GMT+05:3x",
            "GMT+0a:30",
            "GMT*05:30",
        ] {
            assert_eq!(parse_offset_to_minutes(text), 0, "{text:?}");
        }
        assert_eq!(parse_offset_to_minutes("GMT+14:00"), 840);
        assert_eq!(parse_offset_to_minutes("GMT-12:00"), -720);
    }
}

mod reading {
    use super::*;

    fn read(date: &str, time: &str, zone: &str) -> Result<Option<i64>, String> {
        parse_date_time(date, time, zone, &Fake)
    }

    // `parseDateTimeInput` › "parses valid date and time in UTC".
    #[test]
    fn a_date_and_time_in_utc() {
        let ms = read("2024-01-15", "12:00", "UTC").unwrap().unwrap();
        assert_eq!(utc_fields(ms), (2024, 1, 15, 12, 0));
    }

    // › "parses valid date and time in a non-UTC timezone": 12:00 EST is 17:00 UTC.
    #[test]
    fn a_date_and_time_in_new_york() {
        let ms = read("2024-01-15", "12:00", "America/New_York")
            .unwrap()
            .unwrap();
        assert_eq!(utc_fields(ms).3, 17);
    }

    // › "returns null for empty date" and "…empty time".
    #[test]
    fn an_empty_date_or_time_is_none() {
        assert_eq!(read("", "12:00", "UTC"), Ok(None));
        assert_eq!(read("2024-01-15", "", "UTC"), Ok(None));
    }

    // › "returns null for malformed date".
    #[test]
    fn a_malformed_date_is_none() {
        assert_eq!(read("not-a-date", "12:00", "UTC"), Ok(None));
        assert_eq!(read("2024-01", "12:00", "UTC"), Ok(None));
        assert_eq!(read("2024-01-15-09", "12:00", "UTC"), Ok(None));
        assert_eq!(read("2024-01-15", "noon", "UTC"), Ok(None));
        assert_eq!(read("2024-01-15", "12", "UTC"), Ok(None));
    }

    // › "returns null for invalid month" and "…invalid hour".
    #[test]
    fn a_month_a_day_an_hour_or_a_minute_out_of_range_is_none() {
        assert_eq!(read("2024-13-01", "12:00", "UTC"), Ok(None));
        assert_eq!(read("2024-00-01", "12:00", "UTC"), Ok(None));
        assert_eq!(read("2024-01-32", "12:00", "UTC"), Ok(None));
        assert_eq!(read("2024-01-00", "12:00", "UTC"), Ok(None));
        assert_eq!(read("2024-01-15", "25:00", "UTC"), Ok(None));
        assert_eq!(read("2024-01-15", "12:60", "UTC"), Ok(None));
        assert!(read("2024-12-31", "23:59", "UTC").unwrap().is_some());
        assert!(read("2024-01-01", "00:00", "UTC").unwrap().is_some());
    }

    // › "handles timezone with fractional offset (Asia/Kolkata = UTC+5:30)":
    // 12:00 IST is 06:30 UTC.
    #[test]
    fn a_zone_with_a_half_hour_offset() {
        let ms = read("2024-01-15", "12:00", "Asia/Kolkata")
            .unwrap()
            .unwrap();
        assert_eq!(utc_fields(ms), (2024, 1, 15, 6, 30));
    }

    #[test]
    fn a_zone_the_browser_does_not_know_is_an_error_once_the_text_is_read() {
        assert_eq!(
            read("2024-01-15", "12:00", "Mars/Olympus"),
            Err("Invalid time zone specified: Mars/Olympus".to_owned())
        );
        assert_eq!(read("nope", "12:00", "Mars/Olympus"), Ok(None));
    }

    // `Date.UTC` reads a year from 0 to 99 as 1900 to 1999, and a 31st of a
    // month of 30 days as the 1st of the next.
    #[test]
    fn date_utc_is_followed_where_it_is_odd() {
        let ms = read("0050-01-15", "12:00", "UTC").unwrap().unwrap();
        assert_eq!(utc_fields(ms), (1950, 1, 15, 12, 0));
        let ms = read("2023-04-31", "12:00", "UTC").unwrap().unwrap();
        assert_eq!(utc_fields(ms), (2023, 5, 1, 12, 0));
        let leap = read("2023-02-29", "00:00", "UTC").unwrap().unwrap();
        assert_eq!(utc_fields(leap), (2023, 3, 1, 0, 0));
    }

    // A part that is empty is 0, as `Number("")` is.
    #[test]
    fn an_empty_part_reads_as_zero() {
        let ms = read("2024-01-15", ":30", "UTC").unwrap().unwrap();
        assert_eq!(utc_fields(ms), (2024, 1, 15, 0, 30));
        assert_eq!(read("2024--5", "12:00", "UTC"), Ok(None));
    }
}

mod the_tool {
    use super::*;

    fn run(source: &str, zone: &str, targets: &[&str]) -> Result<Vec<(String, String)>, String> {
        compute(source, zone, targets, &Fake)
            .map(|rows| rows.into_iter().map(|row| (row.label, row.value)).collect())
    }

    #[test]
    fn each_target_has_a_row_named_for_its_city_and_offset() {
        let rows = run(
            "2026-11-10 14:30",
            "UTC",
            &["Asia/Tokyo", "America/New_York"],
        )
        .unwrap();
        assert_eq!(
            rows,
            [
                (
                    "Tokyo — GMT+9, GMT+09:00".to_owned(),
                    "2026-11-10 23:30:00 GMT+9".to_owned()
                ),
                (
                    "New York — GMT-5, GMT-05:00".to_owned(),
                    "2026-11-10 09:30:00 GMT-5".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn no_targets_is_no_rows() {
        assert_eq!(run("2026-11-10 14:30", "UTC", &[]), Ok(vec![]));
    }

    // The source is `YYYY-MM-DD`, a space or a `T`, and `HH:mm` or `HH:mm:ss`,
    // the month, the day and the hour of one or two digits.
    #[test]
    fn the_source_is_read_in_the_forms_the_tool_accepts() {
        for source in [
            "2026-11-10 14:30",
            "2026-11-10T14:30",
            "2026-1-5 4:30",
            "2026-11-10 14:30:59",
            "2026-11-10T14:30:00",
        ] {
            assert!(run(source, "UTC", &["UTC"]).is_ok(), "{source}");
        }
    }

    // A source that is not that, or is a date and time that is not one, is
    // the same message.
    #[test]
    fn anything_else_is_an_error_that_says_the_form() {
        assert_eq!(
            INVALID,
            "Enter a date and time as YYYY-MM-DD HH:mm (e.g. 2026-11-10 14:30)"
        );
        for source in [
            "next tuesday",
            "2026-11-10",
            "14:30",
            "2026-11-10  14:30",
            "26-11-10 14:30",
            "2026-111-10 14:30",
            "2026-11-10 14:3",
            "2026-11-10 14:30:5",
            "2026-11-10 14:30:00:00",
            "2026/11/10 14:30",
            "2026-11-10 14:30 UTC",
            "2026-13-10 14:30",
            "2026-11-10 24:00",
            "２０２６-11-10 14:30",
            "",
        ] {
            assert_eq!(
                run(source, "UTC", &["UTC"]),
                Err(INVALID.to_owned()),
                "{source:?}"
            );
        }
    }

    #[test]
    fn a_zone_the_browser_does_not_know_is_the_browsers_message() {
        assert_eq!(
            run("2026-11-10 14:30", "UTC", &["UTC", "Mars/Olympus"]),
            Err("Invalid time zone specified: Mars/Olympus".to_owned())
        );
        assert_eq!(
            run("2026-11-10 14:30", "Mars/Olympus", &["UTC"]),
            Err("Invalid time zone specified: Mars/Olympus".to_owned())
        );
    }

    #[test]
    fn the_default_zones_leave_out_the_pages_own_and_keep_three() {
        assert_eq!(
            DEFAULT_TARGETS,
            ["UTC", "America/New_York", "Europe/London", "Asia/Tokyo"]
        );
        assert_eq!(
            initial_targets("Asia/Bangkok"),
            ids(&["UTC", "America/New_York", "Europe/London"])
        );
        assert_eq!(
            initial_targets("UTC"),
            ids(&["America/New_York", "Europe/London", "Asia/Tokyo"])
        );
        assert_eq!(
            initial_targets("Asia/Tokyo"),
            ids(&["UTC", "America/New_York", "Europe/London"])
        );
    }

    #[test]
    fn a_city_is_the_last_part_of_the_id_with_spaces() {
        assert_eq!(city_of("America/Argentina/Buenos_Aires"), "Buenos Aires");
        assert_eq!(city_of("UTC"), "UTC");
        assert_eq!(city_of("Etc/GMT+5"), "GMT+5");
    }

    // `formatNow`: the clock with the month, the day, the hour and the minute
    // padded to two digits, and the year as it is.
    #[test]
    fn now_is_a_date_and_a_time_to_the_minute() {
        let clock = Local {
            year: 2026,
            month: 1,
            day: 5,
            hour: 4,
            minute: 7,
            second: 59,
        };
        assert_eq!(format_now(clock), "2026-01-05 04:07");
        let late = Local {
            year: 999,
            month: 12,
            day: 31,
            hour: 23,
            minute: 59,
            second: 0,
        };
        assert_eq!(format_now(late), "999-12-31 23:59");
    }
}

// A zone that names a moment and has no clock for it, as the browser's is for a
// time before the year 1.
mod before_the_year_one {
    use super::*;
    use crate::{Name, Zones};

    struct NoClock;

    impl Zones for NoClock {
        fn time(&self, _: &str, _: i64) -> Option<Local> {
            None
        }

        fn name(&self, _: &str, _: i64) -> Option<Name> {
            Some(Name {
                abbreviation: "UTC".to_owned(),
                offset: "GMT".to_owned(),
            })
        }
    }

    const WHY: &str = "UTC has no clock before the year 1";

    #[test]
    fn a_conversion_says_so_and_not_that_the_zone_is_unknown() {
        assert_eq!(convert(0, "UTC", &NoClock), Err(WHY.to_owned()));
    }

    #[test]
    fn a_reading_says_so_too() {
        assert_eq!(
            parse_date_time("2024-01-15", "12:00", "UTC", &NoClock),
            Err(WHY.to_owned())
        );
    }

    // The year 100 is read as the year 100 in the zone too: its clock there, the
    // year 99, is not read as 1999.
    #[test]
    fn the_year_a_zone_reads_is_not_read_as_a_two_digit_year() {
        let ms = parse_date_time("0100-01-01", "00:00", "America/New_York", &Fake)
            .unwrap()
            .unwrap();
        assert_eq!(utc_fields(ms), (100, 1, 1, 5, 0));
    }
}
