// The list, its index and its search.

use super::*;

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
