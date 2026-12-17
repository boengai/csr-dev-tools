//! The unified format, applied by the system `patch`.

use std::fs::File;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use logic_diff::create_unified_diff;

/// A scratch directory for the `patch` round trip, removed on drop.
///
/// It is made with `create_dir`, which fails if the name is taken, so a
/// directory that another local user made first (say, full of symlinks) is
/// never used, and the files in it are made with `create_new`.
struct Sandbox {
    dir: PathBuf,
    next: usize,
}

impl Sandbox {
    /// `None` only when `patch` is not installed. Any other failure to start it
    /// fails the test, and every apply asserts success, so a broken `patch`
    /// can't make the test pass without checking anything.
    fn new() -> Option<Self> {
        match Command::new("patch")
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
        {
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            Err(error) => unreachable!("`patch` exists but could not be started: {error}"),
            // Only whether it starts matters: BusyBox's `patch` rejects
            // `--version`. A broken `patch` still fails every apply below.
            Ok(_) => {}
        }
        let made = (0..100).find_map(|attempt| {
            let dir =
                std::env::temp_dir().join(format!("csr-diff-318-{}-{attempt}", std::process::id()));
            std::fs::create_dir(&dir)
                .ok()
                .map(|()| Self { dir, next: 0 })
        });
        Some(made.unwrap_or_else(|| unreachable!("no fresh scratch directory")))
    }

    fn write_new(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.dir.join(name);
        File::create_new(&path)
            .and_then(|mut file| file.write_all(contents.as_bytes()))
            .unwrap_or_else(|error| unreachable!("{path:?}: {error}"));
        path
    }

    /// Applies `unified` to `old` with the system `patch` and returns the
    /// patched text. A non-zero exit fails the test.
    fn apply(&mut self, old: &str, unified: &str) -> String {
        self.next += 1;
        let n = self.next;
        let old_file = self.write_new(&format!("old{n}"), old);
        let patch_file = self.write_new(&format!("p{n}"), unified);
        let out_file = self.dir.join(format!("out{n}"));
        let status = Command::new("patch")
            .arg("-s")
            .arg("-o")
            .arg(&out_file)
            .arg(&old_file)
            .arg(&patch_file)
            .status()
            .unwrap_or_else(|error| unreachable!("could not run `patch`: {error}"));
        assert!(
            status.success(),
            "patch rejected the diff ({status}):\n{unified}"
        );
        std::fs::read_to_string(&out_file)
            .unwrap_or_else(|error| unreachable!("{out_file:?}: {error}"))
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        drop(std::fs::remove_dir_all(&self.dir));
    }
}

/// The documents of up to two lines over `a` and `b`, and the empty one.
fn small_documents() -> Vec<String> {
    let mut documents = vec![String::new()];
    for len in 1..=2_usize {
        for n in 0..(1_usize << len) {
            documents.push(
                (0..len)
                    .map(|i| if (n >> i) & 1 == 0 { "a\n" } else { "b\n" })
                    .collect(),
            );
        }
    }
    documents
}

#[test]
fn the_unified_diff_round_trips_through_system_patch() {
    let Some(mut sandbox) = Sandbox::new() else {
        return; // no `patch` on this machine
    };

    // Every ordered pair of distinct documents of up to two lines over {a, b}:
    // each empty and non-empty pair, and each insert and delete at the top and
    // the bottom, on small inputs.
    let documents = small_documents();
    let mut pairs: Vec<(String, String)> = Vec::new();
    for old in &documents {
        for new in &documents {
            if old != new {
                pairs.push((old.clone(), new.clone()));
            }
        }
    }

    // The zero-count shapes on a five-line document: an insert and a delete at
    // the top, the middle and the end, a replacement of 1 by 2, and emptying and
    // filling.
    let five = "a\nb\nc\nd\ne\n";
    for new in [
        "X\na\nb\nc\nd\ne\n",
        "a\nb\nX\nc\nd\ne\n",
        "a\nb\nc\nd\ne\nX\n",
        "b\nc\nd\ne\n",
        "a\nb\nd\ne\n",
        "a\nb\nc\nd\n",
        "a\nb\nc\nX\nY\ne\n",
        "",
    ] {
        pairs.push((five.to_string(), new.to_string()));
    }
    pairs.push((String::new(), five.to_string()));

    for (old, new) in &pairs {
        for context in [0_u32, 3] {
            let unified = create_unified_diff(old, new, context);
            let applied = sandbox.apply(old, &unified);
            assert_eq!(
                &applied, new,
                "context {context}\nold {old:?}\nnew {new:?}\n{unified}"
            );
        }
    }
}
