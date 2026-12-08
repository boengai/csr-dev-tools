//! Where the home page was scrolled to, given back when the browser returns to
//! it, as `main`'s router does (`scrollRestoration`). `main`, the element that
//! scrolls, stays as the pages change. The position is held in memory, so a
//! reload starts at the top (ADR-0032 decision 10).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;

use crate::history::Arrival;

#[derive(Clone, Default)]
struct Memory {
    main: RefCell<Option<Rc<MountedData>>>,
    home: Cell<f64>,
    on_home: Cell<bool>,
}

#[derive(Clone, Copy)]
pub(crate) struct ScrollMemory(CopyValue<Rc<Memory>>);

impl ScrollMemory {
    pub(crate) fn mounted(self, main: Rc<MountedData>) {
        *self.0.read().main.borrow_mut() = Some(main);
    }

    pub(crate) fn scrolled(self, top: f64) {
        let memory = self.0.read();
        if memory.on_home.get() {
            memory.home.set(top);
        }
    }

    /// Told on every draw of the frame, before the page's DOM changes, so the
    /// scroll that a shorter page causes is not taken for the home page's.
    pub(crate) fn home_shows(self, shows: bool) {
        self.0.read().on_home.set(shows);
    }

    fn restore(self) {
        let memory = self.0.read().clone();
        let Some(main) = memory.main.borrow().clone() else {
            return;
        };
        let top = memory.home.get();
        spawn(async move {
            // Only a position is lost where `main` cannot be scrolled.
            main.scroll(PixelsVector2D::new(0.0, top), ScrollBehavior::Instant)
                .await
                .ok();
        });
    }
}

pub(crate) fn use_scroll_memory() -> ScrollMemory {
    use_context_provider(|| ScrollMemory(CopyValue::new(Rc::default())))
}

/// For the home page: once it is drawn, puts back its scroll position if the
/// browser's Back or Forward brought it.
pub(crate) fn use_restored_scroll() {
    let memory = try_use_context::<ScrollMemory>();
    let arrival = try_use_context::<Arrival>();
    use_effect(move || {
        if let Some(memory) = memory
            && arrival.as_ref().is_some_and(Arrival::by_pop)
        {
            memory.restore();
        }
    });
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::future::Future;
    use std::pin::Pin;
    use std::rc::Rc;

    use dioxus::core::NoOpMutations;
    use dioxus::history::{History, MemoryHistory};
    use dioxus::html::MountedResult;
    use dioxus::html::RenderedElementBacking;

    use super::*;
    use crate::history::PathHistory;

    /// Where `main` was last told to scroll.
    #[derive(Clone, Default)]
    struct Scrolled(Rc<Cell<Option<f64>>>);

    impl RenderedElementBacking for Scrolled {
        fn as_any(&self) -> &dyn Any {
            self
        }

        fn scroll(
            &self,
            to: PixelsVector2D,
            _: ScrollBehavior,
        ) -> Pin<Box<dyn Future<Output = MountedResult<()>>>> {
            self.0.set(Some(to.y));
            Box::pin(async { Ok(()) })
        }
    }

    /// The frame's part: `main` mounts, the home page is scrolled to 120, then
    /// a Tool's page shows and scrolls `main` to 0. Then the home page.
    #[component]
    fn Visit() -> Element {
        let scroll = use_scroll_memory();
        let main = use_context::<Scrolled>();
        use_hook(move || {
            scroll.mounted(Rc::new(MountedData::new(main)));
            scroll.home_shows(true);
            scroll.scrolled(120.0);
            scroll.home_shows(false);
            scroll.scrolled(0.0);
            scroll.home_shows(true);
        });
        rsx! {
            Page {}
        }
    }

    #[component]
    fn Page() -> Element {
        use_restored_scroll();
        rsx! {}
    }

    fn scrolled_to(arrive: impl FnOnce(&PathHistory)) -> Option<f64> {
        let browser: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path("/"));
        let history = PathHistory::new(browser);
        arrive(&history);
        let main = Scrolled::default();
        let mut dom = VirtualDom::new(Visit)
            .with_root_context(history.arrival())
            .with_root_context(main.clone());
        dom.rebuild_in_place();
        for _ in 0..3 {
            dom.render_immediate(&mut NoOpMutations);
        }
        main.0.get()
    }

    #[test]
    fn back_returns_to_where_the_home_page_was_scrolled() {
        assert_eq!(
            scrolled_to(|history| history.arrival().set_for_test(true)),
            Some(120.0)
        );
    }

    #[test]
    fn a_link_to_the_home_page_leaves_it_at_the_top() {
        assert_eq!(scrolled_to(|history| history.push("/".to_owned())), None);
    }
}
