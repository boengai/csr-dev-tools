//! A small HTML reader for [`crate::html_to_md`], not an HTML5 parser. Each
//! function takes the text it has yet to read and returns what is left.

mod element;
mod entities;
mod left_out;

use left_out::LeftOut;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum HtmlNode {
    Element {
        tag: String,
        attrs: Vec<(String, String)>,
        children: Vec<HtmlNode>,
    },
    Text(String),
}

impl HtmlNode {
    pub(crate) fn tag(&self) -> Option<&str> {
        match self {
            HtmlNode::Element { tag, .. } => Some(tag),
            HtmlNode::Text(_) => None,
        }
    }

    pub(crate) fn attrs(&self) -> &[(String, String)] {
        match self {
            HtmlNode::Element { attrs, .. } => attrs,
            HtmlNode::Text(_) => &[],
        }
    }

    /// The value of the first attribute called `name`.
    pub(crate) fn attr(&self, name: &str) -> Option<&str> {
        let found = self.attrs().iter().find(|(key, _)| key == name);
        found.map(|(_, value)| value.as_str())
    }

    pub(crate) fn children(&self) -> &[HtmlNode] {
        match self {
            HtmlNode::Element { children, .. } => children,
            HtmlNode::Text(_) => &[],
        }
    }

    pub(crate) fn text_content(&self) -> String {
        match self {
            HtmlNode::Text(text) => text.clone(),
            HtmlNode::Element { children, .. } => {
                children.iter().map(HtmlNode::text_content).collect()
            }
        }
    }
}

fn text_node(text: &str) -> HtmlNode {
    HtmlNode::Text(entities::decode(text))
}

/// Splits `text` before the first `<`.
fn split_text(text: &str) -> (&str, &str) {
    let end = text.find('<').unwrap_or(text.len());
    text.split_at_checked(end).unwrap_or((text, ""))
}

/// What follows the next `>`, or nothing.
fn after_tag_end(rest: &str) -> &str {
    rest.split_once('>').map_or("", |(_, after)| after)
}

/// The name that the closing tag at the start of `rest` names, in lower case.
fn closing_name(rest: &str) -> Option<String> {
    rest.strip_prefix("</").map(|name| {
        let end = |c: char| c == '>' || c.is_ascii_whitespace();
        name.split(end).next().unwrap_or(name).to_lowercase()
    })
}

/// An element whose closing tag has not been read yet.
struct Open {
    tag: String,
    attrs: Vec<(String, String)>,
    children: Vec<HtmlNode>,
}

fn close(open: Open, parents: &mut [Open], top: &mut Vec<HtmlNode>) {
    let nodes = parents
        .last_mut()
        .map_or(top, |parent| &mut parent.children);
    nodes.push(HtmlNode::Element {
        tag: open.tag,
        attrs: open.attrs,
        children: open.children,
    });
}

/// Ends the open elements, innermost first, through the one that the closing
/// tag called `name` names. A tag that names none of them ends them all.
fn close_through(name: Option<&str>, open: &mut Vec<Open>, top: &mut Vec<HtmlNode>) {
    while let Some(ended) = open.pop() {
        let named = name == Some(ended.tag.as_str());
        close(ended, open, top);
        if named {
            break;
        }
    }
}

/// How many elements may be open at once. A deeper one is left out, with its
/// closing tag, and what is in it goes to the element that was open: the tree
/// stays this deep, so walking and dropping it cannot use up the call stack (the
/// Tool runs on a stack of about 1 MiB). A deeper `script`, `style` or
/// `noscript` is skipped, with its content up to its closing tag, which
/// `html_to_markdown` would not render.
const MAX_DEPTH: usize = 256;

/// Reads a document into its top-level nodes. The open elements are kept on a
/// stack here, not on the call stack, which deep nesting would use up.
pub(crate) fn parse_html(mut rest: &str) -> Vec<HtmlNode> {
    let mut top = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    // The elements left out for being too deep, whose closing tags are to come.
    let mut left_out = LeftOut::default();
    // Every turn reads at least one byte, so there are no more turns than bytes.
    for _ in 0..rest.len() {
        if rest.is_empty() {
            break;
        }
        let depth = open.len();
        let nodes = open
            .last_mut()
            .map_or(&mut top, |element| &mut element.children);
        rest = if let Some(comment) = rest.strip_prefix("<!--") {
            comment.split_once("-->").map_or("", |(_, after)| after)
        } else if rest.starts_with("</") {
            // A closing tag is a left-out element's if one of its name is left
            // out, and is the open elements' otherwise.
            let name = closing_name(rest);
            if !name.as_deref().is_some_and(|name| left_out.close(name)) {
                close_through(name.as_deref(), &mut open, &mut top);
            }
            after_tag_end(rest)
        } else if let Some(tag) = rest.strip_prefix('<') {
            let (read, after) = element::parse(tag);
            match read {
                element::Read::Node(node) => nodes.push(node),
                element::Read::Open(element) if depth < MAX_DEPTH => open.push(element),
                element::Read::Open(element) if left_out::is_hidden(&element.tag) => {
                    rest = left_out::after_closing_tag(after, &element.tag);
                    continue;
                }
                element::Read::Open(element) => left_out.push(element.tag),
            }
            after
        } else {
            let (text, after) = split_text(rest);
            nodes.push(text_node(text));
            after
        };
    }
    while let Some(ended) = open.pop() {
        close(ended, &mut open, &mut top);
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(tag: &str, children: Vec<HtmlNode>) -> HtmlNode {
        HtmlNode::Element {
            tag: tag.into(),
            attrs: Vec::new(),
            children,
        }
    }

    fn text(text: &str) -> HtmlNode {
        HtmlNode::Text(text.into())
    }

    #[test]
    fn reads_nested_elements() {
        let inner = element("p", vec![text("inner")]);
        assert_eq!(
            parse_html("<div><p>inner</p></div>"),
            [element("div", vec![inner])]
        );
    }

    #[test]
    fn reads_attributes() {
        let nodes = parse_html("<A Href=\"Url\" hidden>link</a>");
        let attrs = [
            ("href".to_string(), "Url".to_string()),
            ("hidden".to_string(), String::new()),
        ];
        assert_eq!(nodes[0].attrs(), attrs);
        assert_eq!(nodes[0].attr("href"), Some("Url"));
        assert_eq!(nodes[0].text_content(), "link");
    }

    #[test]
    fn a_void_element_takes_no_children() {
        let nodes = parse_html("<br/><img>after");
        let br = element("br", Vec::new());
        let img = element("img", Vec::new());
        assert_eq!(nodes, [br, img, text("after")]);
    }

    #[test]
    fn decodes_entities_in_text() {
        assert_eq!(parse_html("&amp; &lt; &gt;"), [text("& < >")]);
    }

    #[test]
    fn a_text_node_has_no_tag_attributes_or_children() {
        let node = text("a");
        assert_eq!(node.tag(), None);
        assert_eq!(node.attrs(), []);
        assert_eq!(node.children(), []);
    }
}
