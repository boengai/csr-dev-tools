//! The log subscriber: `warn!` and `error!` go to the browser's console at
//! those levels, and nothing else is recorded. It stands in for Dioxus's
//! `logger` feature, which the root manifest leaves off (#1193).

use std::fmt::{Debug, Write};

use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

/// Where a line goes, by its level.
struct Console {
    warn: fn(&str) -> Result<(), platform::Error>,
    error: fn(&str) -> Result<(), platform::Error>,
}

/// Installs the subscriber for the whole app.
pub(crate) fn install() {
    // The one error is a subscriber already in place, and nothing else
    // installs one.
    tracing::subscriber::set_global_default(Console {
        warn: platform::console::warn,
        error: platform::console::error,
    })
    .ok();
}

/// One event as text: where it was logged, then its message and fields.
struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if !self.0.is_empty() {
            self.0.push(' ');
        }
        if field.name() != "message" {
            self.0.push_str(field.name());
            self.0.push('=');
        }
        // Writing to a `String` cannot fail.
        write!(self.0, "{value:?}").ok();
    }
}

impl Subscriber for Console {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= Level::WARN
    }

    // Lets the macros skip everything below a warning without asking.
    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(LevelFilter::WARN)
    }

    fn event(&self, event: &Event<'_>) {
        let metadata = event.metadata();
        let mut line = Line(String::new());
        if let (Some(file), Some(number)) = (metadata.file(), metadata.line()) {
            line.0 = format!("{file}:{number}");
        }
        event.record(&mut line);
        let write = if *metadata.level() == Level::ERROR {
            self.error
        } else {
            self.warn
        };
        // A console that cannot be written has nowhere to say so.
        write(&line.0).ok();
    }

    // Nothing draws a span, so any id serves.
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    thread_local! {
        static LINES: RefCell<Vec<(&'static str, String)>> = const { RefCell::new(Vec::new()) };
    }

    fn keep(method: &'static str, line: &str) {
        LINES.with_borrow_mut(|lines| lines.push((method, line.to_owned())));
    }

    fn console() -> Console {
        Console {
            warn: |line| {
                keep("warn", line);
                Ok(())
            },
            error: |line| {
                keep("error", line);
                Ok(())
            },
        }
    }

    #[test]
    fn a_warning_and_an_error_reach_their_console_methods() {
        let mut logged_at = 0;
        tracing::subscriber::with_default(console(), || {
            logged_at = line!() + 1;
            tracing::warn!(count = 2, "careful: {}", "now");
            tracing::error!("broke");
            tracing::info!("not recorded");
        });
        let at = |line| format!("{}:{line}", file!());
        assert_eq!(
            LINES.take(),
            [
                ("warn", format!("{} careful: now count=2", at(logged_at))),
                ("error", format!("{} broke", at(logged_at + 1))),
            ]
        );
    }

    #[test]
    fn install_makes_it_the_default() {
        install();
        assert!(tracing::dispatcher::get_default(|current| {
            current.is::<Console>()
        }));
    }
}
