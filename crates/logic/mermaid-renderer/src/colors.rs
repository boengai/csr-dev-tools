//! The colour a `box` starts its header with, as Mermaid's `parseBoxData` reads
//! it: `rgb()`, `rgba()`, `hsl()` or `hsla()`, or a word the browser knows as a
//! colour. The rest of the header is the box's title.

use crate::text::{is_space, is_word};

/// What a `rect` is filled with where the `box` had no colour that holds.
pub(crate) const DEFAULT: &str = "rgb(200, 200, 200)";

const FUNCTIONS: [&str; 4] = ["rgb", "rgba", "hsl", "hsla"];
/// The units of an angle, `grad` before `rad`, which it ends with.
const UNITS: [&str; 4] = ["deg", "grad", "rad", "turn"];

/// CSS's named colours, which `box Aqua` and `rect Aqua` both take as `Aqua`.
const NAMES: &[&str] = &[
    "aliceblue",
    "antiquewhite",
    "aqua",
    "aquamarine",
    "azure",
    "beige",
    "bisque",
    "black",
    "blanchedalmond",
    "blue",
    "blueviolet",
    "brown",
    "burlywood",
    "cadetblue",
    "chartreuse",
    "chocolate",
    "coral",
    "cornflowerblue",
    "cornsilk",
    "crimson",
    "currentcolor",
    "cyan",
    "darkblue",
    "darkcyan",
    "darkgoldenrod",
    "darkgray",
    "darkgreen",
    "darkgrey",
    "darkkhaki",
    "darkmagenta",
    "darkolivegreen",
    "darkorange",
    "darkorchid",
    "darkred",
    "darksalmon",
    "darkseagreen",
    "darkslateblue",
    "darkslategray",
    "darkslategrey",
    "darkturquoise",
    "darkviolet",
    "deeppink",
    "deepskyblue",
    "dimgray",
    "dimgrey",
    "dodgerblue",
    "firebrick",
    "floralwhite",
    "forestgreen",
    "fuchsia",
    "gainsboro",
    "ghostwhite",
    "gold",
    "goldenrod",
    "gray",
    "green",
    "greenyellow",
    "grey",
    "honeydew",
    "hotpink",
    "indianred",
    "indigo",
    "ivory",
    "khaki",
    "lavender",
    "lavenderblush",
    "lawngreen",
    "lemonchiffon",
    "lightblue",
    "lightcoral",
    "lightcyan",
    "lightgoldenrodyellow",
    "lightgray",
    "lightgreen",
    "lightgrey",
    "lightpink",
    "lightsalmon",
    "lightseagreen",
    "lightskyblue",
    "lightslategray",
    "lightslategrey",
    "lightsteelblue",
    "lightyellow",
    "lime",
    "limegreen",
    "linen",
    "magenta",
    "maroon",
    "mediumaquamarine",
    "mediumblue",
    "mediumorchid",
    "mediumpurple",
    "mediumseagreen",
    "mediumslateblue",
    "mediumspringgreen",
    "mediumturquoise",
    "mediumvioletred",
    "midnightblue",
    "mintcream",
    "mistyrose",
    "moccasin",
    "navajowhite",
    "navy",
    "oldlace",
    "olive",
    "olivedrab",
    "orange",
    "orangered",
    "orchid",
    "palegoldenrod",
    "palegreen",
    "paleturquoise",
    "palevioletred",
    "papayawhip",
    "peachpuff",
    "peru",
    "pink",
    "plum",
    "powderblue",
    "purple",
    "rebeccapurple",
    "red",
    "rosybrown",
    "royalblue",
    "saddlebrown",
    "salmon",
    "sandybrown",
    "seagreen",
    "seashell",
    "sienna",
    "silver",
    "skyblue",
    "slateblue",
    "slategray",
    "slategrey",
    "snow",
    "springgreen",
    "steelblue",
    "tan",
    "teal",
    "thistle",
    "tomato",
    "transparent",
    "turquoise",
    "violet",
    "wheat",
    "white",
    "whitesmoke",
    "yellow",
    "yellowgreen",
];

/// A header's colour and title. A header with no colour that holds is all title.
pub(crate) fn split(header: &str) -> (&str, &str) {
    colour_length(header)
        .and_then(|length| {
            Some((
                header.get(..length)?,
                header.get(length..)?.trim_matches(is_space),
            ))
        })
        .unwrap_or((DEFAULT, header))
}

fn colour_length(header: &str) -> Option<usize> {
    if let Some(length) = function_length(header) {
        return Some(length);
    }
    let length = header.find(|c: char| !is_word(c)).unwrap_or(header.len());
    let word = header.get(..length)?;
    NAMES
        .iter()
        .any(|name| name.eq_ignore_ascii_case(word))
        .then_some(length)
}

/// A function that holds three or four numbers, up to the first `)`.
fn function_length(header: &str) -> Option<usize> {
    let open = header.find('(')?;
    let name = header.get(..open)?;
    let close = header.find(')')?;
    let inside = header.get(open + 1..close)?;
    let numbers = inside
        .split(|c: char| c == ',' || c == '/' || is_space(c))
        .filter(|part| !part.is_empty());
    let count = numbers.clone().count();
    (FUNCTIONS.iter().any(|f| f.eq_ignore_ascii_case(name))
        && !inside.contains('(')
        && (3..=4).contains(&count)
        && numbers.into_iter().all(is_number))
    .then_some(close + 1)
}

/// A number, maybe signed, with a `%` or an angle unit (`120deg`) after it.
fn is_number(part: &str) -> bool {
    let number = part
        .strip_suffix('%')
        .or_else(|| UNITS.iter().find_map(|unit| part.strip_suffix(unit)))
        .unwrap_or(part);
    number.contains(|c: char| c.is_ascii_digit())
        && number
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-'))
}
