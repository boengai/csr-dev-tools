//! A table as a Markdown pipe table.

use super::{Context, render_nodes};
use crate::html_parse::HtmlNode;

#[derive(Default)]
struct Rows {
    header: Vec<String>,
    body: Vec<Vec<String>>,
}

pub(super) fn render_table(children: &[HtmlNode], out: &mut String) {
    let mut rows = collect_rows(children);
    // Without a header, the first body row becomes one.
    if rows.header.is_empty() {
        if rows.body.is_empty() {
            return;
        }
        rows.header = rows.body.remove(0);
    }
    render_row(&rows.header, out);
    out.push('|');
    for _ in &rows.header {
        out.push_str(" --- |");
    }
    out.push('\n');
    for row in &rows.body {
        render_row(row, out);
    }
}

/// The first row of a `<thead>`, or else the first row outside the three
/// sections, is the header. A `<thead>`'s other rows are dropped.
fn collect_rows(children: &[HtmlNode]) -> Rows {
    let mut rows = Rows::default();
    for child in children {
        match child.tag() {
            Some("thead") => {
                for cells in section_rows(child) {
                    if rows.header.is_empty() {
                        rows.header = cells;
                    }
                }
            }
            Some("tbody" | "tfoot") => rows.body.extend(section_rows(child)),
            Some("tr") if rows.header.is_empty() => rows.header = row_cells(child),
            Some("tr") => rows.body.push(row_cells(child)),
            _ => {}
        }
    }
    rows
}

fn section_rows(section: &HtmlNode) -> impl Iterator<Item = Vec<String>> {
    section
        .children()
        .iter()
        .filter(|row| row.tag() == Some("tr"))
        .map(row_cells)
}

fn row_cells(row: &HtmlNode) -> Vec<String> {
    row.children()
        .iter()
        .filter(|cell| matches!(cell.tag(), Some("th" | "td")))
        .map(|cell| {
            let mut content = String::new();
            render_nodes(cell.children(), &mut content, Context::default());
            content
        })
        .collect()
}

fn render_row(cells: &[String], out: &mut String) {
    out.push('|');
    for cell in cells {
        out.extend([" ", cell.trim(), " |"]);
    }
    out.push('\n');
}
