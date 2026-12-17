//! `main`'s `markdown-table.spec.ts`, case by case, and the grid editor's edits.

use super::*;

fn grid(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|row| row.iter().map(|cell| (*cell).to_owned()).collect())
        .collect()
}

fn lines(data: &[&[&str]], alignments: &[Align]) -> Vec<String> {
    generate(&grid(data), alignments)
        .split('\n')
        .map(str::to_owned)
        .collect()
}

const LEFT: Align = Align::Left;

#[test]
fn it_generates_a_basic_3x3_table_with_left_alignment() {
    let made = lines(
        &[&["A", "B", "C"], &["1", "2", "3"], &["4", "5", "6"]],
        &[LEFT, LEFT, LEFT],
    );
    assert_eq!(made.len(), 4, "header, separator and two data rows");
    assert_eq!(made[0], "| A   | B   | C   |");
    assert_eq!(made[1], "| :-- | :-- | :-- |");
    assert_eq!(made[2], "| 1   | 2   | 3   |");
    assert_eq!(made[3], "| 4   | 5   | 6   |");
}

#[test]
fn it_generates_a_center_alignment_separator() {
    let made = lines(&[&["H1"], &["D1"]], &[Align::Center]);
    assert_eq!(made[1], "| :-: |");
}

#[test]
fn it_generates_a_right_alignment_separator() {
    let made = lines(&[&["H1"], &["D1"]], &[Align::Right]);
    assert_eq!(made[1], "| --: |");
}

#[test]
fn it_handles_mixed_alignments() {
    let made = lines(
        &[&["L", "C", "R"], &["1", "2", "3"]],
        &[LEFT, Align::Center, Align::Right],
    );
    assert_eq!(made[1], "| :-- | :-: | --: |");
}

#[test]
fn it_handles_empty_cells() {
    let made = lines(&[&["H1", "H2"], &["", "data"]], &[LEFT, LEFT]);
    assert_eq!(made, ["| H1  | H2   |", "| :-- | :--- |", "|     | data |"]);
}

#[test]
fn it_escapes_pipe_characters_in_content() {
    let made = lines(&[&["Header"], &["a|b"]], &[LEFT]);
    assert_eq!(made, ["| Header |", "| :----- |", "| a\\|b   |"]);
}

#[test]
fn it_generates_a_single_data_row() {
    let made = lines(&[&["H1", "H2"], &["D1", "D2"]], &[LEFT, LEFT]);
    assert_eq!(made.len(), 3);
}

#[test]
fn it_pads_cells_for_consistent_width() {
    let made = lines(&[&["Short", "LongerHeader"], &["A", "B"]], &[LEFT, LEFT]);
    assert_eq!(
        made,
        [
            "| Short | LongerHeader |",
            "| :---- | :----------- |",
            "| A     | B            |",
        ]
    );
}

#[test]
fn it_generates_a_header_only_table() {
    let made = lines(&[&["H1", "H2"]], &[LEFT, LEFT]);
    assert_eq!(made.len(), 2, "header and separator");
}

#[test]
fn it_returns_empty_for_empty_data() {
    assert_eq!(generate(&[], &[]), "");
    assert_eq!(generate(&[vec![]], &[]), "");
}

/// A cell is trimmed as JavaScript trims, and counted in UTF-16 code units.
#[test]
fn a_cell_is_trimmed_as_javascript_trims_and_counted_in_utf16_units() {
    // U+FEFF is trimmed and U+0085 is not, the other way round from Rust's.
    let made = lines(&[&["\u{feff} a \u{3000}"], &["\u{85}"]], &[LEFT]);
    assert_eq!(made, ["| a   |", "| :-- |", "| \u{85}   |"]);
    // An emoji is two units, a combining mark one, so no padding is added for
    // the second unit of the pair.
    let made = lines(&[&["😀", "e\u{301}"], &["a", "bcd"]], &[LEFT, LEFT]);
    assert_eq!(made[0], "| 😀  | e\u{301}  |");
    assert_eq!(made[2], "| a   | bcd |");
}

#[test]
fn a_ragged_row_stays_as_short_as_it_is_and_a_long_one_is_not_padded_past_the_header() {
    let made = lines(&[&["A", "B"], &["1"], &["1", "2", "3"]], &[LEFT, LEFT]);
    assert_eq!(made[2], "| 1   |");
    assert_eq!(made[3], "| 1   | 2   | 3 |");
}

#[test]
fn a_column_with_no_alignment_is_left_aligned() {
    let made = lines(&[&["A", "B"]], &[Align::Right]);
    assert_eq!(made[1], "| --: | :-- |");
}

#[test]
fn a_column_is_as_wide_as_its_widest_cell_and_at_least_three() {
    let made = lines(&[&["a"], &["abcdef"]], &[Align::Center]);
    assert_eq!(made[0], "| a      |");
    assert_eq!(made[1], "| :----: |");
    let made = lines(&[&["abcd"], &["x"]], &[Align::Center]);
    assert_eq!(made[1], "| :--: |");
}

#[test]
fn an_alignment_goes_round_and_has_its_name() {
    let rounds = [Align::Left, Align::Center, Align::Right, Align::Left];
    for pair in rounds.windows(2) {
        assert_eq!(pair[0].next(), pair[1]);
    }
    let names = [Align::Left, Align::Center, Align::Right].map(Align::name);
    assert_eq!(names, ["left", "center", "right"]);
    assert_eq!(Align::default(), Align::Left);
}

mod table;
