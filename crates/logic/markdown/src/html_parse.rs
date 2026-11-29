//! A small HTML reader for [`crate::html_to_md`], not an HTML5 parser. Each
//! function takes the text it has yet to read and returns what is left.

mod element;
mod entities;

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

pub(crate) fn parse_html(input: &str) -> Vec<HtmlNode> {
    parse_nodes(input, None).0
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

/// Whether `rest` starts with the closing tag of `tag`.
fn closes(rest: &str, tag: &str) -> bool {
    rest.strip_prefix("</").is_some_and(|name| {
        let end = |c: char| c == '>' || c.is_ascii_whitespace();
        name.split(end).next().unwrap_or(name).to_lowercase() == tag
    })
}

/// Reads sibling nodes up to the closing tag of `parent`. Any other closing
/// tag also ends them, and is left for the caller; with no parent it is
/// skipped.
fn parse_nodes<'a>(mut rest: &'a str, parent: Option<&str>) -> (Vec<HtmlNode>, &'a str) {
    let mut nodes = Vec::new();
    while !rest.is_empty() {
        if parent.is_some_and(|tag| closes(rest, tag)) {
            return (nodes, after_tag_end(rest));
        }
        rest = if let Some(comment) = rest.strip_prefix("<!--") {
            comment.split_once("-->").map_or("", |(_, after)| after)
        } else if rest.starts_with("</") {
            if parent.is_some() {
                break;
            }
            after_tag_end(rest)
        } else if let Some(tag) = rest.strip_prefix('<') {
            let (node, after) = element::parse(tag);
            nodes.push(node);
            after
        } else {
            let (text, after) = split_text(rest);
            nodes.push(text_node(text));
            after
        };
    }
    (nodes, rest)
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
