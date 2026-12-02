// A moment read in a zone and shown in another.

use super::*;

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
