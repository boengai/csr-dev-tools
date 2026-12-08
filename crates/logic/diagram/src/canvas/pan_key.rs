//! Whether Space is held to pan, from the page's key events: React Flow's
//! `useKeyPress('Space')`.

/// Where a key was pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PressedIn {
    /// A field that takes typing, which keeps a bare Space.
    Typing,
    /// A button or a link, which Space activates.
    Control,
    #[default]
    Elsewhere,
}

const SPACE: &str = "Space";

/// The key that pans. It counts the keys down, so Space is not it while
/// another key is held already.
#[derive(Clone, Debug, Default)]
pub struct PanKey {
    pressed: Vec<String>,
    held: bool,
}

/// A key by its `code` for Space, and by its `key` for any other.
fn name<'a>(code: &'a str, key: &'a str) -> &'a str {
    if code == SPACE { code } else { key }
}

impl PanKey {
    #[must_use]
    pub const fn held(&self) -> bool {
        self.held
    }

    /// A key went down. `modified` is whether Ctrl, Meta, Shift or Alt was
    /// held. Returns whether to prevent what the key does by itself.
    pub fn down(&mut self, code: &str, key: &str, modified: bool, pressed_in: PressedIn) -> bool {
        if !modified && pressed_in == PressedIn::Typing {
            return false;
        }
        let name = name(code, key);
        if !self.pressed.iter().any(|held| held == name) {
            self.pressed.push(name.to_owned());
        }
        if self.pressed != [SPACE] {
            return false;
        }
        self.held = true;
        modified || pressed_in != PressedIn::Control
    }

    /// A key was let go. Any key lets Space go once Space is down, as React
    /// Flow does it, and Meta forgets the rest: a Mac sends no release for a
    /// key let go while Meta is held.
    pub fn up(&mut self, code: &str, key: &str) {
        if self.pressed.iter().any(|held| held == SPACE) {
            self.reset();
            return;
        }
        let name = name(code, key);
        self.pressed.retain(|held| held != name);
        if key == "Meta" {
            self.pressed.clear();
        }
    }

    /// The page lost the keyboard, so no release will come.
    pub fn reset(&mut self) {
        self.pressed.clear();
        self.held = false;
    }
}
