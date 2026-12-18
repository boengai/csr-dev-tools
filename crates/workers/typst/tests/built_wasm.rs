//! The worker as it ships: the `typst_bg.wasm` and glue that
//! `pnpm run dioxus:workers` built, run under Node (`built_wasm.mjs`). Build the
//! workers first, as for any cargo step that compiles `platform`; this reads
//! what is on disk, so a change to the worker is seen once it is rebuilt.
//!
//! The preview writes each page's SVG into the page, under a CSP with no
//! `'unsafe-inline'` (ADR-0034, the amendment of 2026-11-29), so the wasm's own
//! pages must hold no style and no script.

// In a module so that clippy reads the helpers as test code, as they are.
#[cfg(test)]
mod built {
    use std::fmt::Write as _;
    use std::io::Write as _;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    /// A document with what the translator can make Typst draw, and text that would
    /// be a style or a script if any of it reached the SVG as markup.
    fn document() -> String {
        let mut markdown = include_str!("built_wasm.md").to_owned();
        for (language, code) in [
            ("html", r#"<p style="a" onclick="b"><script>c</script></p>"#),
            ("css", "a { color: red }"),
            ("js", "const a = `b ${c}` // d"),
            ("rust", "fn main() { println!(\"e\"); }"),
            ("xml", "<foreignObject onload='f'/>"),
            ("", "plain <style>"),
        ] {
            write!(markdown, "\n```{language}\n{code}\n```\n").unwrap();
        }
        // Enough for more than one page.
        markdown.push_str(&"\nA line of text.\n".repeat(60));
        markdown
    }

    struct Reply {
        code: Option<i32>,
        stdout: Vec<u8>,
        stderr: String,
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

    fn run(markdown: &str) -> Reply {
        let driver = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/built_wasm.mjs");
        let mut node = Command::new("node")
            .arg(driver)
            .arg(built_folder())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("node runs");
        node.stdin
            .take()
            .unwrap()
            .write_all(markdown.as_bytes())
            .unwrap();
        let output = node.wait_with_output().unwrap();
        Reply {
            code: output.status.code(),
            stdout: output.stdout,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// The pages and the PDF of an answer (`src/request.rs` has the layout).
    fn decode(answer: &[u8]) -> (Vec<String>, &[u8]) {
        fn number(bytes: &[u8]) -> (usize, &[u8]) {
            let (head, rest) = bytes.split_first_chunk::<4>().unwrap();
            (u32::from_le_bytes(*head) as usize, rest)
        }
        let (count, mut rest) = number(answer);
        let svgs = (0..count)
            .map(|_| {
                let (length, after) = number(rest);
                let (svg, after) = after.split_at(length);
                rest = after;
                String::from_utf8(svg.to_vec()).unwrap()
            })
            .collect();
        (svgs, rest)
    }

    /// Where an attribute's value is, outside quotes.
    #[derive(Clone, Copy)]
    enum Value {
        /// Not in one: names are read.
        None,
        /// After the `=`, before the value starts.
        Awaited,
        /// In an unquoted value, which whitespace ends.
        Bare,
    }

    /// Each start tag of `svg`: its name and its attributes' names, in lower case.
    /// A `<` or `=` inside a value is the value's own.
    fn tags(svg: &str) -> Vec<(String, Vec<String>)> {
        let mut tags = Vec::new();
        let mut chars = svg.chars().peekable();
        while chars.by_ref().any(|c| c == '<') {
            if chars.peek() == Some(&'/') {
                continue;
            }
            let mut words = vec![String::new()];
            let mut quote = None;
            let mut value = Value::None;
            for c in chars.by_ref() {
                if let Some(open) = quote {
                    if c == open {
                        quote = None;
                    }
                    continue;
                }
                match (value, c) {
                    (_, '>') => break,
                    (Value::None | Value::Awaited, '"' | '\'') => {
                        quote = Some(c);
                        value = Value::None;
                    }
                    (Value::None, '=') => {
                        value = Value::Awaited;
                        words.push(String::new());
                    }
                    (Value::None, _) if c.is_whitespace() || c == '/' => words.push(String::new()),
                    (Value::None, _) => words.last_mut().unwrap().extend(c.to_lowercase()),
                    (Value::Awaited, _) if c.is_whitespace() => {}
                    (Value::Awaited, _) => value = Value::Bare,
                    (Value::Bare, _) if c.is_whitespace() => {
                        value = Value::None;
                        words.push(String::new());
                    }
                    (Value::Bare, _) => {}
                }
            }
            words.retain(|word| !word.is_empty());
            if !words.is_empty() {
                let name = words.remove(0);
                tags.push((name, words));
            }
        }
        tags
    }

    /// What in `svg` the CSP would refuse, or would run.
    fn forbidden(svg: &str) -> Vec<String> {
        let mut found = Vec::new();
        for (tag, attributes) in tags(svg) {
            let local = tag.rsplit(':').next().unwrap_or_default();
            if ["style", "script", "foreignobject"].contains(&local) {
                found.push(format!("<{tag}"));
            }
            for attribute in attributes {
                if attribute == "style" || attribute.starts_with("on") {
                    found.push(format!("{attribute}="));
                }
            }
        }
        found
    }

    #[test]
    fn the_scanner_finds_each_forbidden_thing() {
        assert_eq!(
            forbidden(concat!(
                r#"<svg STYLE="a"><Style>b</Style><script/><svg:foreignObject x='>' onLoad = "c">"#,
                "</svg:foreignObject></svg>"
            )),
            [
                "style=",
                "<style",
                "<script",
                "<svg:foreignobject",
                "onload="
            ]
        );
        // An unquoted value ends at whitespace, so the next name is read.
        assert_eq!(
            forbidden(r#"<a x=1 style=2 y= a/b="c onload=3><b z=1 onend=4/></a>"#),
            ["style=", "onload=", "onend="]
        );
        assert_eq!(
            forbidden(r#"<a href="https://x/?onload=1&amp;style=<script>"><use/></a>"#),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_built_wasm_writes_pages_with_no_style_and_no_script() {
        let reply = run(&document());
        assert_eq!(reply.code, Some(0), "{}", reply.stderr);
        assert_eq!(reply.stderr, "1", "one progress, when the compile starts");
        let (svgs, pdf) = decode(&reply.stdout);

        assert!(svgs.len() > 1, "{} pages", svgs.len());
        assert!(pdf.starts_with(b"%PDF-"));
        for svg in &svgs {
            assert_eq!(forbidden(svg), Vec::<String>::new());
            let lower = svg.to_lowercase();
            for opening in ["<style", "<script", "<foreignobject", "<!"] {
                assert!(!lower.contains(opening), "{opening}");
            }
            assert!(!lower.contains("javascript:"));
            assert!(svg.starts_with("<svg "), "typst_svg::svg's own page");
        }
        // The document's links reached the page, so the checks above ran over what
        // a user's text can put into an attribute.
        let all = svgs.concat();
        assert!(all.contains(r#"href="https://example.com/?onload=1&amp;style=2""#));
        assert!(all.contains("<use "));
    }

    #[test]
    fn the_built_wasm_answers_blank_input_with_nothing() {
        let reply = run(" \n ");
        assert_eq!(reply.code, Some(0), "{}", reply.stderr);
        assert_eq!(reply.stdout, [0; 4]);
        assert_eq!(reply.stderr, "0");
    }

    #[test]
    fn the_built_wasm_refuses_with_the_message() {
        let reply = run(&"x".repeat(256 * 1024 + 1));
        assert_eq!(reply.code, Some(3), "{}", reply.stderr);
        assert_eq!(
            reply.stderr,
            "Input too large (262,145 characters). Maximum is 262,144 characters."
        );
        assert_eq!(reply.stdout, Vec::<u8>::new());
    }
}
