// What the Tool's helpers make of the source and the zones.

use super::*;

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
