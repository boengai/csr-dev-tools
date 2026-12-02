//! Which files an `accept` takes, `main`'s `matchesAccept` of `src/utils/file.ts`.
//! A dropped file bypasses the picker's filter, so the shell asks again.

/// Whether a file of this name and type satisfies an `<input accept>` string:
/// comma-separated MIME types (`image/png`), `type/*` wildcards, or `.ext`
/// suffixes, compared without regard to case. An empty `accept` takes anything.
pub(super) fn matches(accept: &str, name: &str, mime_type: &str) -> bool {
    let name = name.to_lowercase();
    let mime_type = mime_type.to_lowercase();
    let mut tokens = accept
        .split(',')
        .map(|token| token.trim().to_lowercase())
        .filter(|token| !token.is_empty())
        .peekable();
    if tokens.peek().is_none() {
        return true;
    }
    tokens.any(|token| {
        if token.starts_with('.') {
            name.ends_with(&token)
        } else if let Some(kind) = token.strip_suffix('*').filter(|kind| kind.ends_with('/')) {
            mime_type.starts_with(kind)
        } else {
            mime_type == token
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_types_match_without_regard_to_case() {
        assert!(matches("image/png, image/jpeg", "a.png", "image/png"));
        assert!(matches("image/png", "a.png", "IMAGE/PNG"));
        assert!(!matches("image/png,image/jpeg", "a.gif", "image/gif"));
    }

    #[test]
    fn a_wildcard_matches_the_whole_kind() {
        assert!(matches("image/*", "a.gif", "image/gif"));
        assert!(!matches("image/*", "a.txt", "text/plain"));
    }

    #[test]
    fn a_suffix_is_matched_against_the_name() {
        assert!(matches(".svg", "icon.SVG", ""));
        assert!(!matches(".svg", "icon.png", ""));
    }

    #[test]
    fn an_empty_accept_takes_anything() {
        assert!(matches("", "a.bin", ""));
        assert!(matches(" , ", "a.bin", ""));
    }

    #[test]
    fn a_file_of_no_type_is_not_an_image() {
        assert!(!matches("image/*", "a.png", ""));
    }

    #[test]
    fn a_star_alone_is_not_a_wildcard() {
        assert!(!matches("*", "a.png", "image/png"));
    }
}
