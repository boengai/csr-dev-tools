//! Links the app's wasm without `wasm-ld`'s string tail merging.
//!
//! At the level rustc links with, `wasm-ld` stores a read-only string that is
//! the end of another string inside that other one, and a `format!`'s template
//! is such a string. `dx`'s `wasm-split` moves a symbol only some Tool modules
//! use into those modules, so a template whose end is such a symbol stops short
//! in the main module whenever the Tool on the page lacks the symbol: Hash
//! Generator's toast timers keyed `"1-"` for `"1-Speak-0"`, and the page
//! panicked with `invalid key` (issue 482).

use std::io::Write;

fn main() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32") {
        writeln!(std::io::stdout(), "cargo::rustc-link-arg-bins=-O0")?;
    }
    Ok(())
}
