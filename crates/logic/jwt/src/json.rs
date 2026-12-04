//! `JSON.parse`, into the values it makes. A string is the UTF-16 JavaScript
//! holds, so that a lone surrogate written `\ud800` survives to be written back
//! as `JSON.stringify` writes it.

use std::collections::HashMap;

use crate::number::js_number;

/// How deep an array or object may sit in another. V8's parser gives up at a
/// depth of its stack; this is a bound of ours, well inside the page's.
pub const MAX_DEPTH: usize = 256;

/// The longest a number may be written, in characters. Rust's float parser
/// clamps the exponent it reads, so a number whose digits offset a large
/// exponent (`0.` and 700,000 zeros and `1e700005`, which is 10000) is read as
/// zero; JavaScript reads it right. No claim is that long, so a longer number
/// is refused instead of read wrong.
pub(crate) const MAX_NUMBER_CHARS: usize = 1024;

pub(crate) type Utf16 = Vec<u16>;

pub(crate) enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(Utf16),
    Array(Vec<Value>),
    Object(Object),
}

/// An object's properties, as `JSON.parse` leaves them: a key written twice is
/// one property, in the place of its first and with the value of its last.
#[derive(Default)]
pub(crate) struct Object {
    entries: Vec<(Utf16, Value)>,
}

impl Object {
    /// The property named `name`.
    pub(crate) fn get(&self, name: &str) -> Option<&Value> {
        let name: Utf16 = name.encode_utf16().collect();
        self.entries
            .iter()
            .find_map(|(key, value)| (*key == name).then_some(value))
    }

    /// The properties in the order `JSON.stringify` writes them: the keys that
    /// are array indices, lowest first, then the rest as they came.
    pub(crate) fn ordered(&self) -> Vec<&(Utf16, Value)> {
        let mut indices: Vec<(u32, &(Utf16, Value))> = Vec::new();
        let mut others = Vec::new();
        for entry in &self.entries {
            match array_index(&entry.0) {
                Some(index) => indices.push((index, entry)),
                None => others.push(entry),
            }
        }
        indices.sort_by_key(|(index, _)| *index);
        indices
            .into_iter()
            .map(|(_, entry)| entry)
            .chain(others)
            .collect()
    }
}

/// The index a key names, if it is the canonical form of one from 0 to 2³² − 2.
fn array_index(key: &[u16]) -> Option<u32> {
    let digits: Option<Vec<u32>> = key
        .iter()
        .map(|unit| char::from_u32(u32::from(*unit)).and_then(|digit| digit.to_digit(10)))
        .collect();
    let digits = digits?;
    if digits.is_empty() || digits.len() > 10 || (digits[0] == 0 && digits.len() > 1) {
        return None;
    }
    let index = digits
        .into_iter()
        .try_fold(0_u64, |index, digit| Some(index * 10 + u64::from(digit)))?;
    u32::try_from(index).ok().filter(|index| *index != u32::MAX)
}

/// `JSON.parse(text)`, or `None` where it throws, and for a depth past
/// [`MAX_DEPTH`].
pub(crate) fn parse(text: &str) -> Option<Value> {
    let mut parser = Parser {
        text: text.as_bytes(),
        at: 0,
    };
    let value = parser.value(0)?;
    parser.space();
    (parser.at == parser.text.len()).then_some(value)
}

struct Parser<'a> {
    text: &'a [u8],
    at: usize,
}

impl<'a> Parser<'a> {
    /// The bytes from here that `accept` takes, which are passed over.
    fn run(&mut self, accept: fn(u8) -> bool) -> &'a [u8] {
        let rest = self.text.get(self.at..).unwrap_or_default();
        let length = rest
            .iter()
            .position(|byte| !accept(*byte))
            .unwrap_or(rest.len());
        self.at += length;
        &rest[..length]
    }

    fn space(&mut self) {
        self.run(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'));
    }

    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn eat(&mut self, byte: u8) -> Option<()> {
        (self.peek() == Some(byte)).then(|| self.at += 1)
    }

    fn word(&mut self, word: &str, value: Value) -> Option<Value> {
        let end = self.at + word.len();
        (self.text.get(self.at..end)? == word.as_bytes()).then(|| {
            self.at = end;
            value
        })
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        self.space();
        match self.peek()? {
            b'{' => self.object(depth + 1),
            b'[' => self.array(depth + 1),
            b'"' => self.string().map(Value::String),
            b't' => self.word("true", Value::Bool(true)),
            b'f' => self.word("false", Value::Bool(false)),
            b'n' => self.word("null", Value::Null),
            _ => self.number(),
        }
    }

    fn array(&mut self, depth: usize) -> Option<Value> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.at += 1;
        let mut items = Vec::new();
        self.space();
        if self.eat(b']').is_some() {
            return Some(Value::Array(items));
        }
        // Each round takes a value and a comma, which are a byte at least.
        for _ in 0..self.text.len() {
            items.push(self.value(depth)?);
            self.space();
            if self.eat(b',').is_none() {
                self.eat(b']')?;
                return Some(Value::Array(items));
            }
        }
        None
    }

    fn object(&mut self, depth: usize) -> Option<Value> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.at += 1;
        let mut object = Object::default();
        let mut places: HashMap<Utf16, usize> = HashMap::new();
        self.space();
        if self.eat(b'}').is_some() {
            return Some(Value::Object(object));
        }
        for _ in 0..self.text.len() {
            self.space();
            let key = self.string()?;
            self.space();
            self.eat(b':')?;
            let value = self.value(depth)?;
            if let Some(place) = places.get(&key) {
                object.entries[*place].1 = value;
            } else {
                places.insert(key.clone(), object.entries.len());
                object.entries.push((key, value));
            }
            self.space();
            if self.eat(b',').is_none() {
                self.eat(b'}')?;
                return Some(Value::Object(object));
            }
        }
        None
    }

    fn number(&mut self) -> Option<Value> {
        let start = self.at;
        self.eat(b'-');
        if self.eat(b'0').is_none() {
            self.digits()?;
        }
        if self.eat(b'.').is_some() {
            self.digits()?;
        }
        if self.eat(b'e').is_some() || self.eat(b'E').is_some() {
            self.eat(b'+').or_else(|| self.eat(b'-'));
            self.digits()?;
        }
        let text = std::str::from_utf8(&self.text[start..self.at]).ok()?;
        if text.len() > MAX_NUMBER_CHARS {
            return None;
        }
        text.parse().ok().map(Value::Number)
    }

    /// At least one digit.
    fn digits(&mut self) -> Option<()> {
        (!self.run(|byte| byte.is_ascii_digit()).is_empty()).then_some(())
    }

    fn string(&mut self) -> Option<Utf16> {
        self.eat(b'"')?;
        let mut units = Utf16::new();
        // Each round takes a run and then a quote or an escape: a byte at least.
        for _ in 0..self.text.len() {
            let run = self.run(|byte| !matches!(byte, b'"' | b'\\' | 0..=0x1f));
            units.extend(std::str::from_utf8(run).ok()?.encode_utf16());
            match self.peek()? {
                b'"' => {
                    self.at += 1;
                    return Some(units);
                }
                b'\\' => {
                    self.at += 1;
                    units.push(self.escape()?);
                }
                _ => return None,
            }
        }
        None
    }

    fn escape(&mut self) -> Option<u16> {
        let unit = match self.peek()? {
            b'"' => 0x22,
            b'\\' => 0x5c,
            b'/' => 0x2f,
            b'b' => 0x08,
            b'f' => 0x0c,
            b'n' => 0x0a,
            b'r' => 0x0d,
            b't' => 0x09,
            b'u' => {
                let digits = self.text.get(self.at + 1..self.at + 5)?;
                let digits = std::str::from_utf8(digits).ok()?;
                if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
                    return None;
                }
                self.at += 4;
                u16::from_str_radix(digits, 16).ok()?
            }
            _ => return None,
        };
        self.at += 1;
        Some(unit)
    }
}

impl Value {
    /// `typeof value === 'number'`, and the number.
    pub(crate) fn number(&self) -> Option<f64> {
        match self {
            Self::Number(number) => Some(*number),
            _ => None,
        }
    }
}

/// The number as `JSON.stringify` writes it: `null` for one it cannot.
pub(crate) fn number_text(number: f64) -> String {
    if number.is_finite() {
        js_number(number)
    } else {
        "null".to_owned()
    }
}
