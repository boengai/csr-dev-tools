//! Whether a colour profile can stand behind an `ICCBased` colour space of the
//! PDF: sound in its header and tag table, of the colour space the image's
//! channels say, and of a class a viewer can convert with.

use crate::bytes::{be32, has};

const HEADER: usize = 128;
/// A profile is a few KB to a few MB: a "profile" larger than this is a bomb.
const MAX_BYTES: usize = 16 * 1024 * 1024;
/// More tags than a real profile has.
const MAX_TAGS: usize = 1024;
/// Input, display, output and colour-space profiles. Device-link, abstract and
/// named-colour profiles cannot back a PDF colour space.
const CLASSES: [&[u8]; 4] = [b"mntr", b"scnr", b"prtr", b"spac"];
/// What a viewer converts with when there is no lookup table: all of these.
const RGB_TAGS: [&[u8]; 6] = [b"rXYZ", b"gXYZ", b"bXYZ", b"rTRC", b"gTRC", b"bTRC"];
const GREY_TAGS: [&[u8]; 1] = [b"kTRC"];

/// Whether `profile` describes `components` device channels, 3 for RGB or 1
/// for grey, and may be carried. CMYK is not: the JPEG route inverts it apart.
pub(crate) fn is_usable(profile: &[u8], components: u8) -> bool {
    let (space, needed): (&[u8], &[&[u8]]) = match components {
        1 => (b"GRAY", &GREY_TAGS),
        3 => (b"RGB ", &RGB_TAGS),
        _ => return false,
    };
    if profile.len() > MAX_BYTES {
        return false;
    }
    let Some(tags) = tag_names(profile) else {
        return false;
    };
    (tags.contains(&&b"A2B0"[..]) || needed.iter().all(|tag| tags.contains(tag)))
        && usize::try_from(be32(profile, 0).unwrap_or(0)).is_ok_and(|size| size == profile.len())
        && profile.get(8).is_some_and(|version| *version <= 4)
        && has(profile, 36, b"acsp")
        && has(profile, 16, space)
        && CLASSES.iter().any(|class| has(profile, 12, class))
}

/// The names in the profile's tag table, or `None` when the table or a tag
/// reaches past the end.
fn tag_names(profile: &[u8]) -> Option<Vec<&[u8]>> {
    let count = usize::try_from(be32(profile, HEADER)?).ok()?;
    let table = HEADER + 4;
    if count > MAX_TAGS {
        return None;
    }
    let mut names = Vec::with_capacity(count);
    for at in (table..table + count * 12).step_by(12) {
        let offset = usize::try_from(be32(profile, at + 4)?).ok()?;
        let size = usize::try_from(be32(profile, at + 8)?).ok()?;
        if offset.checked_add(size)? > profile.len() {
            return None;
        }
        names.push(profile.get(at..at + 4)?);
    }
    Some(names)
}

#[cfg(test)]
mod tests;
