//! The notice that ships with every embedded font (#897, `docs/quality/gates.md`
//! → "Font notices").
//!
//! A font's licence asks for its text, its copyright and, for a GPL font, a
//! pointer to its source, in a form a user can read. The site serves one file
//! for all of them, `public/licenses/fonts/NOTICE.txt`, with one block per font
//! file, beside the texts the blocks name. A wasm file cannot carry them, and a
//! worker's folder holds exactly its worker's files.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use logic_shared::bytes_to_hex;
use logic_shared::sha256::compute;

use crate::Finding;

/// Where the site serves the notice and the licence texts it names.
pub const NOTICE_DIR: &str = "public/licenses/fonts";
/// The notice itself.
pub const NOTICE: &str = "public/licenses/fonts/NOTICE.txt";

/// The extensions of a file that holds a font.
const FONT_EXTENSIONS: [&str; 7] = ["otf", "ttf", "ttc", "woff", "woff2", "pfb", "eot"];

/// What a block says about its font.
const FIELDS: [&str; 7] = [
    "Name",
    "Version",
    "Copyright",
    "Licence",
    "Texts",
    "Source",
    "SHA-256",
];

/// Folders the walk over the tree leaves out, by name: builds and installed packages.
const SKIPPED: [&str; 2] = ["target", "node_modules"];

/// The must-fail fixtures of this check hold fonts on purpose. Only this path is
/// left out: a folder called `fixtures` anywhere else is searched.
const FIXTURES: &str = "crates/gates/fixtures";

/// The trees a font can be embedded from. `wasm` is React's crates, still in
/// the workspace until cutover.
const SEARCHED: [&str; 3] = ["crates", "wasm", "public"];

/// Whether a path is a file that holds a font.
pub fn is_font_file(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, extension)| {
        FONT_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
    })
}

/// One font's block of the notice.
#[derive(Debug)]
pub struct Block {
    /// The font file's name, which heads the block.
    pub file: String,
    /// Its line in the notice.
    pub line: usize,
    fields: BTreeMap<String, String>,
}

impl Block {
    fn field(&self, name: &str) -> &str {
        self.fields.get(name).map_or("", |value| value.trim())
    }
}

/// The blocks of a notice. A block starts at an unindented line that names a
/// font file, and its indented `Key: value` lines follow. Any other unindented
/// line, a heading or the introduction, ends the block, so the indented lines
/// after it belong to none.
pub fn parse_notice(text: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut open = false;
    for (index, line) in text.lines().enumerate() {
        if line.starts_with(char::is_whitespace) {
            let Some(block) = blocks.last_mut().filter(|_| open) else {
                continue;
            };
            if let Some((key, value)) = line.split_once(':') {
                block
                    .fields
                    .insert(key.trim().to_owned(), value.trim().to_owned());
            }
        } else if is_font_file(line.trim()) {
            open = true;
            blocks.push(Block {
                file: line.trim().to_owned(),
                line: index + 1,
                fields: BTreeMap::new(),
            });
        } else if !line.trim().is_empty() {
            open = false;
        }
    }
    blocks
}

/// The font files of a tree, by path from `root`, each with its SHA-256.
pub fn embedded_fonts(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut found = BTreeMap::new();
    for top in SEARCHED {
        walk(root, &root.join(top), &mut found)?;
    }
    Ok(found)
}

fn walk(root: &Path, dir: &Path, found: &mut BTreeMap<String, String>) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    let entries =
        fs::read_dir(dir).map_err(|error| format!("cannot read {}: {error}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        let name = path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            if !SKIPPED.contains(&name.as_str()) && relative != FIXTURES {
                walk(root, &path, found)?;
            }
        } else if is_font_file(&name) {
            let bytes = fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            found.insert(relative, bytes_to_hex(&compute(&bytes)));
        }
    }
    Ok(())
}

/// The files of the notice's folder, with their sizes: the texts a block can
/// name. A folder, or a link that points nowhere, is no text.
pub fn notice_texts(root: &Path) -> BTreeMap<String, u64> {
    let Ok(entries) = fs::read_dir(root.join(NOTICE_DIR)) else {
        return BTreeMap::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let meta = fs::metadata(entry.path())
                .ok()
                .filter(fs::Metadata::is_file)?;
            Some((entry.file_name().to_string_lossy().into_owned(), meta.len()))
        })
        .collect()
}

/// The whole check over a tree: its fonts against its notice.
pub fn check_tree(root: &Path) -> Result<Vec<Finding>, String> {
    let Ok(notice) = fs::read_to_string(root.join(NOTICE)) else {
        let message = "has no notice, so no embedded font has one".to_owned();
        return Ok(vec![Finding::new("font-notice", NOTICE, 0, message)]);
    };
    Ok(check(
        &parse_notice(&notice),
        &embedded_fonts(root)?,
        &notice_texts(root),
    ))
}

/// Every embedded font has a block with its name and its SHA-256, and every
/// block is complete: its fields are there, its texts are files of the
/// notice's folder, and its source says where. A block no font matches is
/// stale. `fonts` maps a font file's path to its SHA-256, and `texts` the
/// files beside the notice to their sizes.
pub fn check(
    blocks: &[Block],
    fonts: &BTreeMap<String, String>,
    texts: &BTreeMap<String, u64>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (path, sha) in fonts {
        let name = path.rsplit('/').next().unwrap_or(path);
        let named: Vec<&Block> = blocks.iter().filter(|block| block.file == name).collect();
        if named.is_empty() {
            let message = format!("{name} (SHA-256 {sha}) has no block in {NOTICE}");
            findings.push(Finding::new("font-notice", path, 0, message));
        } else if !named.iter().any(|block| block.field("SHA-256") == sha) {
            let message = format!(
                "{NOTICE} gives {name} another SHA-256: the font changed, so its block must follow it"
            );
            findings.push(Finding::new("font-notice", path, 0, message));
        }
    }
    let present: BTreeSet<(&str, &str)> = fonts
        .iter()
        .map(|(path, sha)| (path.rsplit('/').next().unwrap_or(path), sha.as_str()))
        .collect();
    let mut seen = BTreeSet::new();
    for block in blocks {
        findings.extend(check_block(block, texts));
        if !seen.insert((block.file.as_str(), block.field("SHA-256"))) {
            let message = format!("{} has two blocks with the same SHA-256", block.file);
            findings.push(Finding::new("font-notice", NOTICE, block.line, message));
        }
        if !present.contains(&(block.file.as_str(), block.field("SHA-256"))) {
            let message = format!(
                "{} is not an embedded font (or has another SHA-256)",
                block.file
            );
            findings.push(Finding::new(
                "font-notice-stale",
                NOTICE,
                block.line,
                message,
            ));
        }
    }
    findings
}

fn check_block(block: &Block, texts: &BTreeMap<String, u64>) -> Vec<Finding> {
    let hit = |message: String| Finding::new("font-notice", NOTICE, block.line, message);
    let mut findings: Vec<Finding> = FIELDS
        .iter()
        .filter(|name| block.field(name).is_empty())
        .map(|name| hit(format!("{} has no `{name}`", block.file)))
        .collect();
    let sha = block.field("SHA-256");
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    if !sha.is_empty() && (sha.len() != 64 || !sha.bytes().all(hex)) {
        findings.push(hit(format!(
            "{}: SHA-256 is not 64 lowercase hex digits",
            block.file
        )));
    }
    let source = block.field("Source");
    if !source.is_empty()
        && !["https://", "http://", "git://"]
            .iter()
            .any(|scheme| source.starts_with(scheme))
    {
        findings.push(hit(format!("{}: Source is not a URL", block.file)));
    }
    for text in block.field("Texts").split_whitespace() {
        if texts.get(text).copied().unwrap_or(0) == 0 {
            findings.push(hit(format!(
                "{} names {text}, which is not a file in {NOTICE_DIR}",
                block.file
            )));
        }
    }
    findings
}
