//! The longest document the worker takes, of each script, in the wasm as it
//! ships (`built_wasm_limit.mjs`, under Node, from the folder that `pnpm run
//! dioxus:workers` built): it compiles within a time and a memory bound.
//!
//! The limit counts characters (#905), so what it allows in bytes is up to four
//! times what a Latin text of the same length is. These bounds are what the
//! limit has to keep true for every script, in the two shapes that cost Typst
//! most per character: plain paragraphs, and words in emphasis, strong text and
//! code, which it lays out as runs of their own.

// In a module so that clippy reads the helpers as test code, as they are.
#[cfg(test)]
mod built {
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::Duration;

    /// The characters `request.rs` takes.
    const LIMIT: usize = 256 * 1024;

    /// A third of the page's 60 s limit for a compile (`ui`'s `compiler.rs`): a
    /// device several times slower than the one that runs this still finishes.
    /// The longest take about 4 s under Node on a desktop.
    const TIME_BOUND: Duration = Duration::from_secs(20);

    /// The wasm memory after the longest compile. It is the same on every
    /// machine, and the most of the six is 326 MiB: this is 1.5 times that, so a
    /// change that makes a long document cost twice the memory fails here, before
    /// a phone's browser ends the tab.
    const MEMORY_BOUND: u64 = 512 * 1024 * 1024;

    struct Compiled {
        time: Duration,
        memory: u64,
        pages: u64,
        pdf: bool,
    }

    fn built_folder() -> PathBuf {
        let workers =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../platform/assets/workers");
        let folders: Vec<PathBuf> = std::fs::read_dir(&workers)
            .into_iter()
            .flatten()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let name = path.file_name().and_then(|name| name.to_str());
                name.is_some_and(|name| name.starts_with("worker-typst-dxh"))
            })
            .collect();
        assert_eq!(
            folders.len(),
            1,
            "{} holds no one built Typst worker: run `pnpm run dioxus:assets` and \
             `pnpm run dioxus:workers`",
            workers.display()
        );
        folders.into_iter().next().unwrap()
    }

    fn compile(script: &str, shape: &str, characters: usize) -> Compiled {
        let driver = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/built_wasm_limit.mjs");
        let output = Command::new("node")
            .arg(driver)
            .arg(built_folder())
            .args([script, shape, &characters.to_string()])
            .output()
            .expect("node runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{script} {shape}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let numbers: Vec<u64> = stdout
            .split_whitespace()
            .map(|number| number.parse().unwrap())
            .collect();
        let [milliseconds, memory, pages, pdf] = numbers[..] else {
            panic!("{script} {shape}: unexpected output {stdout:?}");
        };
        Compiled {
            time: Duration::from_millis(milliseconds),
            memory,
            pages,
            pdf: pdf == 1,
        }
    }

    #[test]
    fn the_longest_document_of_each_script_compiles_within_the_bounds() {
        for script in ["latin", "cjk", "emoji"] {
            for shape in ["plain", "marked"] {
                let compiled = compile(script, shape, LIMIT);
                let what = format!(
                    "{script} {shape}: {:?}, {} MiB, {} pages",
                    compiled.time,
                    compiled.memory / (1024 * 1024),
                    compiled.pages
                );
                assert!(compiled.pdf && compiled.pages > 1, "{what}: no document");
                assert!(compiled.time < TIME_BOUND, "{what}: too slow");
                assert!(compiled.memory < MEMORY_BOUND, "{what}: too much memory");
            }
        }
    }
}
