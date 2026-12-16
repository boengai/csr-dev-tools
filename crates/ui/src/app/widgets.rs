//! The six dashboard widgets, `main`'s `src/pages/home`: each a Tool's tile or
//! the button that adds one.

use dioxus::prelude::*;
use registry::ToolKey;

use super::ToolViews;
use super::layout::{self, Dashboard};
use super::picker::Picker;
use crate::components::card::{Card, CardVariant};
use crate::components::noto_emoji::{Emoji, NotoEmoji};

pub(super) const WIDGETS: u32 = 6;

#[component]
pub(super) fn Widgets(views: ToolViews) -> Element {
    let dashboard = layout::use_dashboard();
    let mut picking = use_signal(|| None::<u32>);
    rsx! {
        Grid {
            for position in 0..WIDGETS {
                Slot { key: "{position}",
                    SuspenseBoundary {
                        fallback: |_| rsx! {
                            WidgetLoading {}
                        },
                        Widget {
                            views,
                            dashboard,
                            position,
                            on_add: move |()| picking.set(Some(position)),
                        }
                    }
                }
            }
        }
        Picker {
            dashboard,
            position: picking(),
            on_dismiss: move |()| picking.set(None),
        }
    }
}

/// The grid with every widget still loading, for while the widgets' own module
/// downloads: six placeholders, where the six widgets then stand.
#[component]
pub fn DashboardLoading() -> Element {
    rsx! {
        Grid {
            for position in 0..WIDGETS {
                Slot { key: "{position}", WidgetLoading {} }
            }
        }
    }
}

#[component]
fn Grid(children: Element) -> Element {
    rsx! {
        div { class: "flex grow flex-wrap gap-6 p-6 pb-[calc(1.5rem+var(--safe-area-inset-bottom))] pl-[max(1.5rem,env(safe-area-inset-left))] pr-[max(1.5rem,env(safe-area-inset-right))]",
            {children}
        }
    }
}

#[component]
fn Slot(children: Element) -> Element {
    rsx! {
        section {
            class: "flex min-h-[12rem] w-full flex-col tablet:aspect-2/3 tablet:w-[calc(100%/2-1rem)] laptop:aspect-auto laptop:h-[calc(50dvh-3.75rem-var(--safe-area-inset-top)/2)] laptop:w-[calc(100%/3-1rem)]",
            "data-testid": "dashboard-widget",
            {children}
        }
    }
}

#[component]
fn WidgetLoading() -> Element {
    rsx! {
        div { class: "flex grow flex-col items-center justify-center rounded-card bg-primary/10",
            NotoEmoji { emoji: Emoji::Robot, size: 120 }
        }
    }
}

#[component]
fn Widget(
    views: ToolViews,
    dashboard: Dashboard,
    position: u32,
    on_add: EventHandler<()>,
) -> Element {
    let Some(tool) = dashboard.tool_at(position) else {
        return rsx! {
            AddButton { on_add }
        };
    };
    rsx! {
        // Keyed in a list of one, so another Tool in the widget starts afresh.
        for tool in [tool] {
            ToolCard {
                key: "{tool.as_str()}",
                views,
                dashboard,
                position,
                tool,
            }
        }
    }
}

#[component]
fn ToolCard(views: ToolViews, dashboard: Dashboard, position: u32, tool: ToolKey) -> Element {
    rsx! {
        Card {
            variant: CardVariant::Tile,
            title: tool.tool().name,
            on_close: move |()| dashboard.set(position, None),
            {(views.0)(tool)}
        }
    }
}

#[component]
fn AddButton(on_add: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "flex size-full items-center justify-center rounded-card border-3 border-dashed border-gray-800 text-gray-800 transition-[opacity,scale,translate,border-color,color] duration-200 ease-out hover:-translate-y-1 hover:border-primary hover:text-primary starting:translate-y-[10px] starting:scale-95 starting:opacity-0",
            r#type: "button",
            onclick: move |_| on_add.call(()),
            PlusIcon {}
        }
    }
}

#[component]
fn PlusIcon() -> Element {
    rsx! {
        svg {
            fill: "none",
            height: "120",
            stroke: "currentColor",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            stroke_width: "2",
            view_box: "0 0 24 24",
            width: "120",
            xmlns: "http://www.w3.org/2000/svg",
            path { d: "M5 12h14" }
            path { d: "M12 5v14" }
        }
    }
}
