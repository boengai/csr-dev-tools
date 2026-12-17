//! The panel beside the canvas: which one is open, and the parts they share.

mod code;
mod dbml;
pub(crate) mod export;
pub(crate) mod import;
pub(crate) mod list;

use dioxus::prelude::*;
use ui::primitives::select::{Select, SelectOption, SelectSize, SelectWidth};

use logic_diagram::SqlDialect;

/// The seven panels. One is open at a time, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Panel {
    Dbml,
    DiagramList,
    ImportSql,
    ImportJsonSchema,
    ExportSql,
    ExportMermaid,
    ExportTypescript,
}

#[derive(Clone, Copy)]
pub(crate) struct Panels(pub(crate) Signal<Option<Panel>>);

impl Panels {
    pub(crate) fn open(self) -> Option<Panel> {
        (self.0)()
    }

    /// Opens `panel`, or closes it if it is the one open.
    pub(crate) fn toggle(mut self, panel: Panel) {
        let next = (*self.0.peek() != Some(panel)).then_some(panel);
        self.0.set(next);
    }

    fn close(mut self) {
        self.0.set(None);
    }
}

#[component]
pub(crate) fn OpenPanel() -> Element {
    let Some(panel) = use_context::<Panels>().open() else {
        return rsx! {};
    };
    match panel {
        Panel::Dbml => rsx! {
            dbml::DbmlPanel {}
        },
        Panel::DiagramList => rsx! {
            list::ListPanel {}
        },
        Panel::ImportSql => rsx! {
            import::SqlImport {}
        },
        Panel::ImportJsonSchema => rsx! {
            import::JsonSchemaImport {}
        },
        Panel::ExportSql => rsx! {
            export::SqlExport {}
        },
        Panel::ExportMermaid => rsx! {
            export::MermaidExport {}
        },
        Panel::ExportTypescript => rsx! {
            export::TypescriptExport {}
        },
    }
}

#[component]
fn Close() -> Element {
    let panels = use_context::<Panels>();
    rsx! {
        button {
            class: "cursor-pointer text-xs text-gray-400 hover:text-white",
            r#type: "button",
            onclick: move |_| panels.close(),
            "Close"
        }
    }
}

/// A panel's title row with its `Close`.
#[component]
fn Title(title: &'static str) -> Element {
    rsx! {
        div { class: "flex items-center justify-between border-b border-gray-800 px-3 py-2",
            span { class: "text-xs font-bold text-white", "{title}" }
            Close {}
        }
    }
}

/// `main`'s `DiagramSidePanel`: the title row, a row of controls if there are
/// any, a body that scrolls, and a footer.
#[component]
pub(crate) fn SidePanel(
    title: &'static str,
    test_id: &'static str,
    #[props(default)] wide: bool,
    controls: Option<Element>,
    footer: Element,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "flex shrink-0 flex-col border-l border-gray-800 bg-gray-950",
            class: if wide { "w-96" } else { "w-80" },
            "data-testid": test_id,
            Title { title }
            if let Some(controls) = controls {
                div { class: "flex items-center gap-2 border-b border-gray-800 px-3 py-2",
                    {controls}
                }
            }
            div { class: "flex-1 overflow-auto p-3", {children} }
            div { class: "border-t border-gray-800 px-3 py-2", {footer} }
        }
    }
}

const DIALECTS: [(SqlDialect, &str); 3] = [
    (SqlDialect::Postgresql, "PostgreSQL"),
    (SqlDialect::Mysql, "MySQL"),
    (SqlDialect::Sqlite, "SQLite"),
];

/// "Dialect:" and its select.
#[component]
fn Dialect(dialect: Signal<SqlDialect>) -> Element {
    let mut dialect = dialect;
    let options = use_hook(|| {
        DIALECTS
            .map(|(each, label)| SelectOption::new(each.as_str(), label))
            .to_vec()
    });
    rsx! {
        span { class: "text-xs text-gray-400", "Dialect:" }
        Select {
            aria_label: "SQL dialect",
            size: SelectSize::Compact,
            width: SelectWidth::Fit,
            options,
            value: Some(dialect().as_str().to_owned()),
            on_change: move |chosen: String| {
                if let Some((each, _)) = DIALECTS
                    .iter()
                    .find(|(each, _)| each.as_str() == chosen)
                {
                    dialect.set(*each);
                }
            },
        }
    }
}
