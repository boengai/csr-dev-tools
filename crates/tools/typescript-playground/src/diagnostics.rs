//! The diagnostics list: what `main`'s `handleValidation` keeps of Monaco's
//! markers, and the words its status region says about them.

use bridges::monaco::{Marker, Severity};

/// How serious a diagnostic is. `main` lists errors and warnings, and no hint
/// or information.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Level {
    Error,
    Warning,
}

/// One row of the list: where the marker starts, and what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Diagnostic {
    pub(crate) column: u32,
    pub(crate) level: Level,
    pub(crate) line: u32,
    pub(crate) message: String,
}

impl Diagnostic {
    /// The row's name for assistive technology, `main`'s `aria-label`.
    pub(crate) fn name(&self) -> String {
        let level = match self.level {
            Level::Error => "Error",
            Level::Warning => "Warning",
        };
        format!("{level} on line {}: {}", self.line, self.message)
    }
}

/// The errors and warnings among `markers`, in Monaco's order, each at the
/// line and column its marker starts.
pub(crate) fn kept(markers: Vec<Marker>) -> Vec<Diagnostic> {
    markers
        .into_iter()
        .filter_map(|marker| {
            let level = match marker.severity {
                Severity::Error => Level::Error,
                Severity::Warning => Level::Warning,
                Severity::Hint | Severity::Info => return None,
            };
            Some(Diagnostic {
                column: marker.column,
                level,
                line: marker.line,
                message: marker.message,
            })
        })
        .collect()
}

/// `1 error`, `2 errors, 1 warning`: the counts above the list, with a part
/// left out when there is none of it.
pub(crate) fn summary(diagnostics: &[Diagnostic]) -> String {
    let count = |wanted| diagnostics.iter().filter(|d| d.level == wanted).count();
    let part = |n: usize, noun: &str| format!("{n} {noun}{}", if n == 1 { "" } else { "s" });
    let (errors, warnings) = (count(Level::Error), count(Level::Warning));
    match (errors, warnings) {
        (0, 0) => String::new(),
        (errors, 0) => part(errors, "error"),
        (0, warnings) => part(warnings, "warning"),
        (errors, warnings) => format!("{}, {}", part(errors, "error"), part(warnings, "warning")),
    }
}
