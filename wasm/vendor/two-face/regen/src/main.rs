//! Rebuilds `../generated/syntaxes-fancy-no-newlines.bin` and
//! `../NOTICE-SYNTAXES.md` from two-face 0.4.5's own set (`../PATCHED.md`,
//! "Regenerating the set").
//!
//! ```text
//! cargo run --manifest-path wasm/vendor/two-face/regen/Cargo.toml -- <unpacked two-face-0.4.5>
//! ```
//!
//! A syntax that is not in [`KEEP`] stays in its place in the set but empty,
//! because the syntaxes that stay point at each other's contexts by position.
//! The output is the same on every run: the maps are ordered, and the
//! compression is `flate2`'s, pinned by `Cargo.lock`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_derive::{Deserialize, Serialize};
use syntect::parsing::Scope;
use syntect::parsing::syntax_definition::Context;

/// The syntaxes that stay, by name. The last five groups are what the others
/// need: a syntax another one embeds, or a syntax that is half of a pair.
const KEEP: &[&str] = &[
    // The fallback `syntect` makes of a syntax that is not there.
    "Plain Text",
    // JavaScript, TypeScript, JSX and TSX.
    "JavaScript",
    "TypeScript",
    "TypeScriptReact",
    // The web.
    "JSON",
    "HTML",
    "CSS",
    "SCSS",
    "XML",
    // The rest of the list.
    "Rust",
    "Python",
    "Bourne Again Shell (bash)",
    "SQL",
    "YAML",
    "TOML",
    "Markdown",
    "Go",
    "Java",
    "C",
    "C++",
    "C#",
    "PHP",
    "Ruby",
    "Diff",
    "Dockerfile",
    // Needed by the above: the SCSS file is half Sass.
    "Sass",
    // Needed by the above: the regular expressions of JavaScript, Python and PHP.
    "Regular Expressions (Javascript)",
    "Regular Expressions (Python)",
    "Regular Expressions (PHP)",
    // Needed by the above: Java's doc comments, PHP's code, the shell's
    // builtins, Ruby's shell, and the Dockerfile that has `RUN` in bash.
    "Javadoc",
    "PHP Source",
    "commands-builtin-shell-bash",
    "Shell-Unix-Generic",
    "Dockerfile (with bash)",
];

/// Extensions the full set has no syntax for, and the syntax that takes them.
const EXTRA_EXTENSIONS: &[(&str, &str)] = &[("TypeScriptReact", "jsx")];

/// The licence folders, in the two-face acknowledgements, of the syntaxes that
/// stay and have a licence file of their own. The rest come from
/// sublimehq/Packages, which the acknowledgements give no licence file.
const LICENCE_FOLDERS: &[&str] = &[
    "syntaxes/01_Packages/Rust/",
    "syntaxes/02_Extra/Docker/",
    "syntaxes/02_Extra/SCSS_Sass/",
    "syntaxes/02_Extra/TOML/",
    "syntaxes/02_Extra/TypeScript/",
];

/// The size of the file this was written for, so a different one fails here.
const FULL_SET_BYTES: usize = 920_515;

/// `syntect::parsing::SyntaxSet`, field for field as `bincode` writes it.
#[derive(Serialize, Deserialize)]
struct Set {
    syntaxes: Vec<Syntax>,
    path_syntaxes: Vec<(String, usize)>,
}

/// `syntect::parsing::SyntaxReference`, with the lazy part as the bytes it is.
#[derive(Serialize, Deserialize)]
struct Syntax {
    name: String,
    file_extensions: Vec<String>,
    scope: Scope,
    first_line_match: Option<String>,
    hidden: bool,
    variables: BTreeMap<String, String>,
    lazy: Vec<u8>,
}

/// `syntect`'s `LazyContexts`, with a `ContextId` as the pair of positions it is.
#[derive(Serialize, Deserialize)]
struct Lazy<C> {
    context_ids: BTreeMap<String, (usize, usize)>,
    contexts: Vec<C>,
}

/// `two_face::acknowledgement::License`, with its type left as the number it is.
#[derive(Serialize, Deserialize)]
struct Licence {
    ty: u32,
    text: String,
    rel_path: String,
}

/// `two_face::acknowledgement::Acknowledgements`.
#[derive(Serialize, Deserialize)]
struct Acknowledgements {
    for_syntaxes: Vec<Licence>,
    for_themes: Vec<Licence>,
}

fn main() {
    let two_face = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("the unpacked two-face-0.4.5"),
    );
    let generated = two_face.join("generated");
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");

    let full = std::fs::read(generated.join("syntaxes-fancy-no-newlines.bin")).unwrap();
    assert_eq!(full.len(), FULL_SET_BYTES, "not two-face 0.4.5's set");
    let mut set: Set = syntect::dumps::from_uncompressed_data(&full).unwrap();

    let keep: BTreeSet<usize> = set
        .syntaxes
        .iter()
        .enumerate()
        .filter(|(_, s)| KEEP.contains(&s.name.as_str()))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(keep.len(), KEEP.len(), "a name in KEEP is not in the set");

    // The contexts of a dropped syntax that a kept one still points at.
    let mut wanted: BTreeMap<usize, usize> = BTreeMap::new();
    for &i in &keep {
        let lazy: Lazy<Context> = syntect::dumps::from_binary(&set.syntaxes[i].lazy);
        for (syntax, context) in context_ids(&format!("{:?}", lazy.contexts)) {
            if !keep.contains(&syntax) {
                let len = wanted.entry(syntax).or_insert(0);
                *len = (*len).max(context + 1);
            }
        }
    }

    for (i, syntax) in set.syntaxes.iter_mut().enumerate() {
        if keep.contains(&i) {
            for (name, extension) in EXTRA_EXTENSIONS {
                if syntax.name == *name {
                    assert!(!syntax.file_extensions.iter().any(|e| e == extension));
                    syntax.file_extensions.push((*extension).to_string());
                }
            }
            continue;
        }
        // Contexts that are empty are what `syntect`'s linker makes of an
        // `embed` of a syntax that is not there: the text stays plain until the
        // embed's escape. A syntax with no name and no extension is one no
        // token finds, and `main` is there for a parse that starts in it.
        let contexts = wanted.get(&i).copied().unwrap_or(0).max(1);
        let lazy = Lazy {
            context_ids: BTreeMap::from([("main".to_string(), (i, 0))]),
            contexts: vec![Context::new(false); contexts],
        };
        *syntax = Syntax {
            name: String::new(),
            file_extensions: Vec::new(),
            scope: Scope::new("").unwrap(),
            first_line_match: None,
            hidden: true,
            variables: BTreeMap::new(),
            lazy: syntect::dumps::dump_binary(&lazy),
        };
    }
    set.path_syntaxes.retain(|(_, i)| keep.contains(i));
    syntect::dumps::dump_to_uncompressed_file(
        &set,
        out.join("generated/syntaxes-fancy-no-newlines.bin"),
    )
    .unwrap();

    let acknowledgements = std::fs::read(generated.join("acknowledgements_full.bin")).unwrap();
    let acknowledgements: Acknowledgements = syntect::dumps::from_binary(&acknowledgements);
    let mut notice = String::from(
        "# Licences of the syntaxes in this set\n\n\
         Written by `regen`. Each text is the licence file two-face 0.4.5 lists for the\n\
         folder the syntax was taken from, for the syntaxes that stay in the set and that\n\
         have a licence file of their own. The others come from sublimehq/Packages.\n\n",
    );
    for folder in LICENCE_FOLDERS {
        for licence in acknowledgements
            .for_syntaxes
            .iter()
            .filter(|l| l.rel_path.starts_with(folder))
        {
            writeln!(
                notice,
                "## {}\n\n````text\n{}\n````\n",
                licence.rel_path,
                licence.text.trim_end()
            )
            .unwrap();
        }
    }
    std::fs::write(out.join("NOTICE-SYNTAXES.md"), notice).unwrap();
    eprintln!("kept {} of {} syntaxes", keep.len(), set.syntaxes.len());
}

/// Every `ContextId { syntax_index, context_index }` in a `Debug` string: the
/// fields are not public, and the type has no other way out.
fn context_ids(debug: &str) -> Vec<(usize, usize)> {
    let mut ids = Vec::new();
    let mut rest = debug;
    while let Some(at) = rest.find("syntax_index: ") {
        rest = &rest[at + "syntax_index: ".len()..];
        let syntax = number(rest);
        let at = rest
            .find("context_index: ")
            .expect("a context index follows");
        let context = number(&rest[at + "context_index: ".len()..]);
        ids.push((syntax, context));
    }
    ids
}

fn number(s: &str) -> usize {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap();
    s[..end].parse().unwrap()
}
