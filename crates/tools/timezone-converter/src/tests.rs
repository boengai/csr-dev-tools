//! What the Tool hands the logic and the shell, over a zone that stands still.
//! The logic's own tests hold the conversions.

use logic_timezone_converter::{Local, Name, Zones as LogicZones};
use ui::shells::transformer::Stored;

use super::*;

// Every zone is UTC, except one that does not exist.
struct Utc;

impl LogicZones for Utc {
    fn time(&self, zone: &str, ms: i64) -> Option<Local> {
        (zone != "Mars/Olympus").then_some(Local {
            year: 2026,
            month: 11,
            day: 10,
            hour: u32::try_from(ms / 3_600_000).ok()?,
            minute: 30,
            second: 0,
        })
    }

    fn name(&self, zone: &str, _: i64) -> Option<Name> {
        (zone != "Mars/Olympus").then(|| Name {
            abbreviation: "UTC".to_owned(),
            offset: "GMT".to_owned(),
        })
    }
}

fn chosen(source: &str, targets: &[&str]) -> String {
    let targets: Vec<String> = targets.iter().map(|&zone| zone.to_owned()).collect();
    Chosen::encode(source, &targets)
}

#[test]
fn each_target_is_a_row_with_a_copy() {
    let rows = rows(
        "2026-11-10 14:30",
        &chosen("UTC", &["Asia/Tokyo", "Europe/London"]),
        &Utc,
    )
    .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].label, "Tokyo — UTC, GMT");
    assert_eq!(rows[1].label, "London — UTC, GMT");
    assert!(rows.iter().all(|row| row.copy));
}

// `main` trims the source before it reads it.
#[test]
fn the_source_is_trimmed_as_main_trims_it() {
    let chosen = chosen("UTC", &["UTC"]);
    assert!(rows("\u{feff} 2026-11-10 14:30\n", &chosen, &Utc).is_ok());
}

#[test]
fn a_source_that_is_no_date_and_time_says_the_form() {
    assert_eq!(
        rows("next tuesday", &chosen("UTC", &["UTC"]), &Utc),
        Err("Enter a date and time as YYYY-MM-DD HH:mm (e.g. 2026-11-10 14:30)".to_owned())
    );
}

#[test]
fn a_zone_the_browser_does_not_know_is_its_message() {
    assert_eq!(
        rows("2026-11-10 14:30", &chosen("UTC", &["Mars/Olympus"]), &Utc),
        Err("Invalid time zone specified: Mars/Olympus".to_owned())
    );
}

#[test]
fn no_targets_is_no_rows() {
    assert_eq!(
        rows("2026-11-10 14:30", &chosen("UTC", &[]), &Utc),
        Ok(vec![])
    );
}

// What `main` wrote, byte for byte, comes back as the source and the zones
// it held (`e2e/stored-values/golden.json`, `…/current`), and what the Tool
// saves from them is that text again, in `main`'s order.
#[test]
fn what_main_saved_is_restored_and_written_back_as_it_was() {
    let text = r#"{"source":"2026-11-10 14:30","sourceTz":"Asia/Bangkok","targetTzIds":["UTC","America/New_York","Europe/London"]}"#;
    let fields: Fields = serde_json::from_str(text).unwrap();
    let (source, chosen) = fields.restored();
    assert_eq!(source, "2026-11-10 14:30");
    let chosen = chosen.unwrap();
    let parts = Chosen::of(&chosen);
    assert_eq!(parts.source(), "Asia/Bangkok");
    assert_eq!(
        parts.targets().collect::<Vec<_>>(),
        ["UTC", "America/New_York", "Europe/London"]
    );
    assert_eq!(
        serde_json::to_string(&Fields::of(&source, &chosen)).unwrap(),
        text
    );
}

// With no browser the page's zone is UTC, and the targets are the default
// ones but UTC.
#[test]
fn the_fields_start_on_the_pages_zone_and_the_default_targets() {
    let (source, restored) = Fields::default().restored();
    assert_eq!(source, "");
    assert_eq!(
        restored.as_deref(),
        Some(chosen("UTC", &["America/New_York", "Europe/London", "Asia/Tokyo"]).as_str())
    );
}

// No zones are known with no browser: the pickers list UTC alone, which the
// logic adds where the browser leaves it out.
#[test]
fn without_a_browser_the_list_holds_utc_and_now_writes_nothing() {
    let zones = list();
    assert_eq!(zones.len(), 1);
    assert_eq!(zones[0].id, "UTC");
    assert_eq!(browser::now("Asia/Tokyo"), None);
}

// Asked again in the same minute, the index is the one built, not another.
#[test]
fn the_index_is_built_once_in_a_minute() {
    assert!(Rc::ptr_eq(&index(), &index()));
}

#[test]
fn a_search_ignores_the_whitespace_javascript_trims() {
    let tokens = vec!["tokyo".to_owned()];
    assert!(find("\u{feff}", &tokens));
    assert!(find(" TOKYO ", &tokens));
    assert!(!find("osaka", &tokens));
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(TimezoneConverterEntry(()).into_element().is_ok());
}
