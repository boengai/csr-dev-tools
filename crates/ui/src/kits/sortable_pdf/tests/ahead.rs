//! The reads of one pick: two at once, handed over in the order picked.

use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use crate::kits::sortable_pdf::ahead::in_order;

/// A read that the test ends when it likes.
#[derive(Clone, Default)]
struct Read {
    started: Rc<Cell<bool>>,
    ended: Rc<Cell<bool>>,
}

impl Read {
    async fn run(self, name: char) -> char {
        poll_fn(|_| {
            self.started.set(true);
            if self.ended.get() {
                Poll::Ready(name)
            } else {
                Poll::Pending
            }
        })
        .await
    }
}

fn three() -> [Read; 3] {
    <[Read; 3]>::default()
}

fn started(reads: &[Read; 3]) -> [bool; 3] {
    reads.each_ref().map(|read| read.started.get())
}

#[test]
fn the_second_read_starts_while_the_first_is_under_way_and_the_third_waits() {
    let reads = three();
    let handed = RefCell::new(Vec::new());
    let mut all = pin!(in_order(
        reads
            .clone()
            .into_iter()
            .zip('a'..)
            .map(|(read, name)| read.run(name)),
        |name| handed.borrow_mut().push(name),
    ));
    let mut context = Context::from_waker(Waker::noop());

    assert_eq!(all.as_mut().poll(&mut context), Poll::Pending);
    assert_eq!(started(&reads), [true, true, false]);
    assert_eq!(*handed.borrow(), Vec::<char>::new());
}

#[test]
fn results_are_handed_over_in_the_order_given_not_the_order_they_end() {
    let reads = three();
    let handed = RefCell::new(Vec::new());
    let mut all = pin!(in_order(
        reads
            .clone()
            .into_iter()
            .zip('a'..)
            .map(|(read, name)| read.run(name)),
        |name| handed.borrow_mut().push(name),
    ));
    let mut context = Context::from_waker(Waker::noop());

    // The second ends first: it waits for the first, and still counts as one
    // of the two, so the third does not start.
    reads[1].ended.set(true);
    assert_eq!(all.as_mut().poll(&mut context), Poll::Pending);
    assert_eq!(*handed.borrow(), Vec::<char>::new());
    assert_eq!(started(&reads), [true, true, false]);

    reads[0].ended.set(true);
    assert_eq!(all.as_mut().poll(&mut context), Poll::Pending);
    assert_eq!(*handed.borrow(), ['a', 'b']);
    assert_eq!(started(&reads), [true, true, true]);

    reads[2].ended.set(true);
    assert_eq!(all.as_mut().poll(&mut context), Poll::Ready(()));
    assert_eq!(*handed.borrow(), ['a', 'b', 'c']);
}

#[test]
fn no_reads_end_at_once() {
    let mut all = pin!(in_order(
        std::iter::empty::<std::future::Ready<()>>(),
        |()| {}
    ));
    let mut context = Context::from_waker(Waker::noop());
    assert_eq!(all.as_mut().poll(&mut context), Poll::Ready(()));
}
