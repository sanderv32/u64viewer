use std::collections::BTreeSet;

use minifb::Key;
use serde::Serialize;

/// A key of the C64 keyboard matrix, named as the Ultimate REST API's
/// `KeyboardInput` schema names it, plus `restore` (wired to NMI).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum C64Key {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    #[serde(rename = "0")]
    Digit0,
    #[serde(rename = "1")]
    Digit1,
    #[serde(rename = "2")]
    Digit2,
    #[serde(rename = "3")]
    Digit3,
    #[serde(rename = "4")]
    Digit4,
    #[serde(rename = "5")]
    Digit5,
    #[serde(rename = "6")]
    Digit6,
    #[serde(rename = "7")]
    Digit7,
    #[serde(rename = "8")]
    Digit8,
    #[serde(rename = "9")]
    Digit9,
    InstDel,
    Return,
    CursorLeftRight,
    CursorUpDown,
    F1,
    F3,
    F5,
    F7,
    LeftShift,
    RightShift,
    Plus,
    Minus,
    Period,
    Colon,
    At,
    Comma,
    Pound,
    Star,
    Semicolon,
    ClrHome,
    Equals,
    ArrowUp,
    Slash,
    ArrowLeft,
    Ctrl,
    Space,
    Commodore,
    RunStop,
    Restore,
}

impl C64Key {
    #[must_use]
    pub fn is_shift(self) -> bool {
        matches!(self, Self::LeftShift | Self::RightShift)
    }
}

use C64Key as K;

/// The C64 keys a host key holds down on the matrix while it is held.
///
/// Digits and punctuation are deliberately absent: their shifted meanings
/// differ between a PC and a C64 layout, so they go through [`from_char`]
/// instead. `restore` is absent because it can only be tapped.
#[must_use]
pub fn host_key(key: Key) -> &'static [C64Key] {
    match key {
        Key::A => &[K::A],
        Key::B => &[K::B],
        Key::C => &[K::C],
        Key::D => &[K::D],
        Key::E => &[K::E],
        Key::F => &[K::F],
        Key::G => &[K::G],
        Key::H => &[K::H],
        Key::I => &[K::I],
        Key::J => &[K::J],
        Key::K => &[K::K],
        Key::L => &[K::L],
        Key::M => &[K::M],
        Key::N => &[K::N],
        Key::O => &[K::O],
        Key::P => &[K::P],
        Key::Q => &[K::Q],
        Key::R => &[K::R],
        Key::S => &[K::S],
        Key::T => &[K::T],
        Key::U => &[K::U],
        Key::V => &[K::V],
        Key::W => &[K::W],
        Key::X => &[K::X],
        Key::Y => &[K::Y],
        Key::Z => &[K::Z],
        Key::Space => &[K::Space],
        Key::Enter | Key::NumPadEnter => &[K::Return],
        Key::Backspace => &[K::InstDel],
        Key::LeftShift => &[K::LeftShift],
        Key::RightShift => &[K::RightShift],
        Key::LeftCtrl | Key::RightCtrl => &[K::Ctrl],
        Key::LeftAlt | Key::RightAlt => &[K::Commodore],
        Key::Tab => &[K::RunStop],
        Key::Home => &[K::ClrHome],
        Key::Down => &[K::CursorUpDown],
        Key::Right => &[K::CursorLeftRight],
        Key::Up => &[K::LeftShift, K::CursorUpDown],
        Key::Left => &[K::LeftShift, K::CursorLeftRight],
        Key::F1 => &[K::F1],
        Key::F2 => &[K::LeftShift, K::F1],
        Key::F3 => &[K::F3],
        Key::F4 => &[K::LeftShift, K::F3],
        Key::F5 => &[K::F5],
        Key::F6 => &[K::LeftShift, K::F5],
        Key::F7 => &[K::F7],
        Key::F8 => &[K::LeftShift, K::F7],
        _ => &[],
    }
}

/// The C64 keys to tap to produce `c`, for characters the matrix path in
/// [`host_key`] does not cover (digits and punctuation).
#[must_use]
pub fn from_char(c: char) -> Option<&'static [C64Key]> {
    Some(match c {
        '0' => &[K::Digit0],
        '1' => &[K::Digit1],
        '2' => &[K::Digit2],
        '3' => &[K::Digit3],
        '4' => &[K::Digit4],
        '5' => &[K::Digit5],
        '6' => &[K::Digit6],
        '7' => &[K::Digit7],
        '8' => &[K::Digit8],
        '9' => &[K::Digit9],
        '!' => &[K::LeftShift, K::Digit1],
        '"' => &[K::LeftShift, K::Digit2],
        '#' => &[K::LeftShift, K::Digit3],
        '$' => &[K::LeftShift, K::Digit4],
        '%' => &[K::LeftShift, K::Digit5],
        '&' => &[K::LeftShift, K::Digit6],
        '\'' => &[K::LeftShift, K::Digit7],
        '(' => &[K::LeftShift, K::Digit8],
        ')' => &[K::LeftShift, K::Digit9],
        '+' => &[K::Plus],
        '-' => &[K::Minus],
        '*' => &[K::Star],
        '/' => &[K::Slash],
        '=' => &[K::Equals],
        ':' => &[K::Colon],
        ';' => &[K::Semicolon],
        ',' => &[K::Comma],
        '.' => &[K::Period],
        '@' => &[K::At],
        '<' => &[K::LeftShift, K::Comma],
        '>' => &[K::LeftShift, K::Period],
        '?' => &[K::LeftShift, K::Slash],
        '[' => &[K::LeftShift, K::Colon],
        ']' => &[K::LeftShift, K::Semicolon],
        '^' => &[K::ArrowUp],
        '_' => &[K::ArrowLeft],
        '£' => &[K::Pound],
        _ => return None,
    })
}

/// Whether a typed character is already delivered by the matrix path
/// (letters and space), so the character callback must ignore it.
#[must_use]
pub fn handled_by_matrix(c: char) -> bool {
    c.is_ascii_alphabetic() || c == ' '
}

/// The set of C64 keys that should be held down for the given held host
/// keys: the union of [`host_key`] over all of them.
#[must_use]
pub fn desired_held(keys: &[Key]) -> BTreeSet<C64Key> {
    keys.iter().flat_map(|&k| host_key(k).iter().copied()).collect()
}
