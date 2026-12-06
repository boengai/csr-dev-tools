//! The names of the results: safe as a file and as a ZIP entry, and not two the
//! same. The Tool names a file as `main`'s `getOutputName` does, and the shell
//! then holds it to what a ZIP can carry (`logic-zip` refuses any other path,
//! and one refused path would fail the whole archive).

use std::collections::{HashMap, HashSet};

/// The longest name, in bytes, that the shell keeps: what file systems hold.
const MAX_NAME_BYTES: usize = 255;
/// What of a long name's end is kept as its extension.
const MAX_EXTENSION_BYTES: usize = 16;
/// What a name with nothing safe in it becomes.
const FALLBACK: &str = "file";
/// The most parts of a ZIP path that are folders and a name.
const MAX_DEPTH: usize = 8;

/// `name` as one path part, with nothing that leaves its folder: a separator, a
/// colon (a drive), a control character (a NUL) and a part made of dots are
/// replaced or refused. A name beyond [`MAX_NAME_BYTES`] is cut from its stem.
pub(in crate::shells::file_processor) fn safe(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|letter| {
            if matches!(letter, '/' | '\\' | ':') || letter.is_control() {
                '_'
            } else {
                letter
            }
        })
        .collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() || cleaned.chars().all(|letter| letter == '.') {
        return FALLBACK.to_owned();
    }
    shorten(cleaned)
}

/// `name` within [`MAX_NAME_BYTES`]: its stem is cut, and a short extension is
/// kept.
fn shorten(name: &str) -> String {
    if name.len() <= MAX_NAME_BYTES {
        return name.to_owned();
    }
    let (stem, extension) = parts(name);
    fit(stem, extension)
}

/// A name as its stem and its extension, where only a short extension is one:
/// a long one is part of the stem, so that a number added to the name always
/// has room.
fn parts(name: &str) -> (&str, &str) {
    match split(name) {
        (stem, extension) if extension.len() <= MAX_EXTENSION_BYTES => (stem, extension),
        _ => (name, ""),
    }
}

/// `stem` cut to the letters that fit before `end` in [`MAX_NAME_BYTES`], then
/// `end`. It is only the stem that is cut, so two ends stay two names.
fn fit(stem: &str, end: &str) -> String {
    let mut kept = String::new();
    for letter in stem.chars() {
        if kept.len() + letter.len_utf8() + end.len() > MAX_NAME_BYTES {
            break;
        }
        kept.push(letter);
    }
    kept + end
}

/// A name as its stem and its extension with the dot, as `main`'s
/// `dedupeFileName` cuts it: a leading dot is not an extension.
fn split(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at_checked(dot).unwrap_or((name, "")),
        _ => (name, ""),
    }
}

/// The names given so far. A name is taken without regard to case, since an
/// extractor on a case-insensitive file system would let `A.png` overwrite
/// `a.png`.
#[derive(Default)]
pub(in crate::shells::file_processor) struct Names {
    taken: HashSet<String>,
    /// The folders of the paths given, for a name that a folder already has.
    folders: HashSet<String>,
    /// The last number that made a name free, by the name that was asked for, so
    /// that a thousand files of one name do not each count from 1.
    resume: HashMap<String, u64>,
}

impl Names {
    /// The safe form of `wanted`, or, if that is taken, `a-1.webp`, `a-2.webp`,
    /// … until one is free, as `main`'s `dedupeFileName`. It is taken from now.
    pub(in crate::shells::file_processor) fn claim(&mut self, wanted: &str) -> String {
        self.take("", &safe(wanted))
    }

    /// [`Names::claim`] for a path inside a ZIP, where `/` separates folders: each
    /// part is made safe by itself, so that a folder stays one, and a path of
    /// more than [`MAX_DEPTH`] parts keeps the rest in its last. A number made
    /// to tell two paths apart goes in the last part. A file and a folder of one
    /// name cannot both be extracted: a name a folder has is numbered, and a
    /// path under a name a file has is kept as one name, folders joined by `_`.
    pub(in crate::shells::file_processor) fn claim_path(&mut self, wanted: &str) -> String {
        let mut parts: Vec<String> = wanted
            .splitn(MAX_DEPTH, '/')
            .filter(|part| !part.is_empty())
            .map(safe)
            .collect();
        let name = parts.pop().unwrap_or_else(|| FALLBACK.to_owned());
        let mut folder = String::new();
        let mut inside = Vec::new();
        for part in &parts {
            folder = folder + part + "/";
            inside.push(folder.trim_end_matches('/').to_lowercase());
        }
        if inside.iter().any(|path| self.taken.contains(path)) {
            return self.take("", &safe(wanted));
        }
        self.folders.extend(inside);
        let name = self.take(&folder, &name);
        folder + &name
    }

    /// `wanted` in `folder`, or the first free number of it. What is compared is
    /// the whole path, and what is kept is the name.
    fn take(&mut self, folder: &str, wanted: &str) -> String {
        let key = format!("{folder}{wanted}").to_lowercase();
        let name = if self.is_taken(&key) {
            self.next_free(folder, wanted, key)
        } else {
            wanted.to_owned()
        };
        self.taken.insert(format!("{folder}{name}").to_lowercase());
        name
    }

    fn is_taken(&self, key: &str) -> bool {
        self.taken.contains(key) || self.folders.contains(key)
    }

    fn next_free(&mut self, folder: &str, wanted: &str, key: String) -> String {
        let (stem, extension) = parts(wanted);
        let mut number = self.resume.get(&key).copied().unwrap_or(0);
        loop {
            number += 1;
            let candidate = fit(stem, &format!("-{number}{extension}"));
            if !self.is_taken(&format!("{folder}{candidate}").to_lowercase()) {
                self.resume.insert(key, number);
                return candidate;
            }
        }
    }
}

/// `csr-dev-tools_<prefix>_<time>.zip`, as `main`'s `mintZipName`.
pub(in crate::shells::file_processor) fn zip_name(prefix: &str, now: i64) -> String {
    format!("csr-dev-tools_{prefix}_{now}.zip")
}

#[cfg(test)]
mod tests;
