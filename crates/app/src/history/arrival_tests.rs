//! How the app came to a page: Back and Forward, or its own push.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use dioxus::history::History;

use super::PathHistory;

type Callback = Arc<dyn Fn() + Send + Sync>;

/// A browser history that keeps the router's callback, to call it as Back does.
#[derive(Default)]
struct Browser(RefCell<Option<Callback>>);

impl History for Browser {
    fn current_route(&self) -> String {
        "/".to_owned()
    }
    fn current_prefix(&self) -> Option<String> {
        None
    }
    fn go_back(&self) {
        if let Some(popped) = self.0.borrow().as_ref() {
            popped();
        }
    }
    fn go_forward(&self) {}
    fn push(&self, _: String) {}
    fn replace(&self, _: String) {}
    fn updater(&self, callback: Callback) {
        *self.0.borrow_mut() = Some(callback);
    }
}

#[test]
fn back_is_a_pop_until_the_next_push() {
    let history = PathHistory::new(Rc::new(Browser::default()));
    let arrival = history.arrival();
    history.updater(Arc::new(|| {}));
    assert!(!arrival.by_pop(), "the first load");

    history.go_back();
    assert!(arrival.by_pop());

    history.push("/".to_owned());
    assert!(!arrival.by_pop());
}
