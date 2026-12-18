//! Boxes made up in many shapes, each with the source the fix has to give: a
//! box that holds only participants stays, and any other becomes a `rect`
//! behind a comment with its title. No word of a source may be lost.

use super::{box_fix, lost_words};

/// The grey a `rect` takes where the `box` had no colour.
const GREY: &str = "rgb(200, 200, 200)";
const CASES: u64 = 6000;

/// A header, the colour a `rect` takes from it, and the title that is left.
const HEADERS: [(&str, &str, &str); 14] = [
    ("", GREY, ""),
    ("Aqua", "Aqua", ""),
    ("Aqua Group", "Aqua", "Group"),
    (
        "rgba(0, 150, 255, 0.1) Scenario A (Worker 1)",
        "rgba(0, 150, 255, 0.1)",
        "Scenario A (Worker 1)",
    ),
    ("transparent", "transparent", ""),
    ("Scenario A", GREY, "Scenario A"),
    ("T#59; x -> y", GREY, "T#59; x -> y"),
    ("rgb(1,2,3) the end", "rgb(1,2,3)", "the end"),
    ("hsl(120, 40%, 50%) เริ่มรัน", "hsl(120, 40%, 50%)", "เริ่มรัน"),
    ("LightBlue box", "LightBlue", "box"),
    ("end", GREY, "end"),
    ("wrap: t", GREY, "wrap: t"),
    ("RGB(1,2,3) 100%", "RGB(1,2,3)", "100%"),
    ("rgb() x", GREY, "rgb() x"),
];
const DECLARATIONS: [&str; 9] = [
    "participant A",
    "actor P as Alice",
    "participant Q as x#59; Out -> Next",
    "participant R as In#59; -> Out",
    "participant S@{ \"type\": \"queue\" }",
    "participant T@{ \"type\": \"queue\" } as Queue",
    "participant U as end",
    "participant V as box",
    "destroy W",
];
const STATEMENTS: [&str; 8] = [
    "A->>B: hi",
    "C-->>D: the end",
    "Alice-)Bob: a -> b",
    "A-xB: x (y)",
    "Note over A: box",
    "activate A",
    "autonumber",
    "Note right of B: end",
];
const COMMENTS: [&str; 4] = ["%% box x; end", "# x; end", "%% A->>B: hi", "# box Aqua"];
const BLOCKS: [&str; 7] = [
    "loop every day",
    "opt maybe",
    "alt a",
    "par a",
    "critical c",
    "break b",
    "rect rgb(1,2,3)",
];

/// A statement as written and as the fix gives it.
struct Piece {
    source: String,
    fixed: String,
    /// A comment, so that nothing may follow on its line.
    comment: bool,
}

struct Maker {
    state: u64,
    pieces: Vec<Piece>,
    /// The boxes that held more than participants.
    converted: u32,
}

impl Maker {
    /// splitmix64, so that the cases are the same on every run.
    fn below(&mut self, limit: usize) -> usize {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((mixed ^ (mixed >> 31)) % limit as u64).unwrap_or_default()
    }

    fn pick(&mut self, list: &[&'static str]) -> &'static str {
        list.get(self.below(list.len()))
            .copied()
            .unwrap_or_default()
    }

    fn plain(&mut self, text: &str, comment: bool) {
        self.pieces.push(Piece {
            source: text.to_owned(),
            fixed: text.to_owned(),
            comment,
        });
    }

    /// Makes some statements; whether any of them is more than a participant's.
    fn statements(&mut self, depth: usize, count: usize) -> bool {
        let mut more = false;
        for _ in 0..count {
            more |= self.statement(depth);
        }
        more
    }

    fn statement(&mut self, depth: usize) -> bool {
        match self.below(10) {
            0..=2 => {
                let text = self.pick(&DECLARATIONS);
                self.plain(text, false);
                false
            }
            3 | 4 => {
                let text = self.pick(&STATEMENTS);
                self.plain(text, false);
                true
            }
            5 => {
                let text = self.pick(&COMMENTS);
                self.plain(text, true);
                false
            }
            6 => {
                self.plain("create participant N", false);
                self.plain("A->>N: hi", false);
                true
            }
            7 if depth < 3 => {
                self.block(depth);
                true
            }
            _ if depth < 3 => {
                self.make_box(depth + 1);
                true
            }
            _ => false,
        }
    }

    fn block(&mut self, depth: usize) {
        let text = self.pick(&BLOCKS);
        self.plain(text, false);
        let count = self.below(3);
        self.statements(depth + 1, count);
        self.plain("end", false);
    }

    fn make_box(&mut self, depth: usize) {
        let (header, colour, title) = HEADERS[self.below(HEADERS.len())];
        let at = self.pieces.len();
        self.plain("", false);
        let count = self.below(4);
        let mut more = self.statements(depth, count);
        if self.below(3) == 0 {
            more |= self.statements(depth, 1);
        }
        self.plain("end", false);
        let keyword = ["box", "BOX", "Box"][self.below(3)];
        let source = format!("{keyword} {header}").trim_end().to_owned();
        let fixed = match (more, title.is_empty()) {
            (false, _) => source.clone(),
            (true, true) => format!("rect {colour}"),
            (true, false) => format!("%% box: {title}\n{{indent}}rect {colour}"),
        };
        self.converted += u32::from(more);
        if let Some(piece) = self.pieces.get_mut(at) {
            *piece = Piece {
                source,
                fixed,
                comment: false,
            };
        }
    }
}

/// The source and the fix of case `number`, and how many boxes are rewritten.
fn case(number: u64) -> (String, String, u32) {
    let mut maker = Maker {
        state: number,
        pieces: Vec::new(),
        converted: 0,
    };
    let count = 1 + maker.below(4);
    for _ in 0..count {
        if maker.below(3) == 0 {
            maker.statements(0, 1);
        } else {
            maker.make_box(0);
        }
    }
    let indent = ["", "  ", "    ", "\t"][maker.below(4)];
    let pieces = std::mem::take(&mut maker.pieces);
    let (mut source, mut fixed) = (String::new(), String::new());
    let mut after_comment = false;
    for piece in &pieces {
        let divide = if source.is_empty() || after_comment || maker.below(4) > 0 {
            format!("\n{indent}")
        } else {
            "; ".to_owned()
        };
        source.push_str(&divide);
        fixed.push_str(&divide);
        source.push_str(&piece.source);
        fixed.push_str(&piece.fixed.replace("{indent}", indent));
        after_comment = piece.comment;
    }
    (
        format!("sequenceDiagram{source}"),
        format!("sequenceDiagram{fixed}"),
        maker.converted,
    )
}

#[test]
fn a_box_is_rewritten_when_it_holds_more_than_participants_and_only_then() {
    let (mut offered, mut converted) = (0, 0);
    for number in 0..CASES {
        let (source, fixed, count) = case(number);
        let expected = (count > 0).then_some(fixed);
        let got = box_fix(&source);
        assert_eq!(got, expected, "case {number}: {source:?}");
        if let Some(fixed) = got {
            assert_eq!(
                lost_words(&source, &fixed),
                Vec::<&str>::new(),
                "case {number}"
            );
            assert_eq!(box_fix(&fixed), None, "case {number}");
            offered += 1;
            converted += count;
        }
    }
    assert_eq!((offered, converted), (4541, 11599));
}
