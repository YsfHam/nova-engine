use std::collections::HashMap;

use winit::keyboard::{NamedKey, SmolStr};

use crate::{events::{Event, EventsQueue}, input::ButtonState};

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub enum Key {
    Backquote,
    Backslash,
    BracketLeft,
    BracketRight,
    Comma,

    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,

    Equal,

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

    Minus,
    Plus,
    Star,
    Period,
    Quote,
    Semicolon,
    Slash,
    AltLeft,
    AltRight,
    Backspace,
    CapsLock,
    Control,
    Enter,
    Shift,
    Space,
    Tab,

    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    Escape,

    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
}

impl TryFrom<winit::keyboard::Key<SmolStr>> for Key {
    type Error = ();

    fn try_from(value: winit::keyboard::Key<SmolStr>) -> Result<Self, Self::Error> {
        match value {
            winit::keyboard::Key::Named(named_key) => named_key.try_into(),
            winit::keyboard::Key::Character(character) => character.try_into(),
            _ => Err(())
        }
    }
}

impl TryFrom<NamedKey> for Key {
    type Error = ();

    fn try_from(value: NamedKey) -> Result<Self, Self::Error> {
        match value {
            NamedKey::Backspace => Ok(Self::Backspace),
            NamedKey::Alt => Ok(Self::AltLeft),
            NamedKey::AltGraph => Ok(Self::AltRight),
            NamedKey::CapsLock => Ok(Self::CapsLock),
            NamedKey::Control => Ok(Self::Control),
            NamedKey::Enter => Ok(Self::Enter),
            NamedKey::Shift => Ok(Self::Shift),
            NamedKey::Space => Ok(Self::Space),
            NamedKey::Tab => Ok(Self::Tab),
            NamedKey::ArrowDown => Ok(Self::ArrowDown),
            NamedKey::ArrowLeft => Ok(Self::ArrowLeft),
            NamedKey::ArrowRight => Ok(Self::ArrowRight),
            NamedKey::ArrowUp => Ok(Self::ArrowUp),
            NamedKey::Escape => Ok(Self::Escape),
            NamedKey::F1 => Ok(Self::F1),
            NamedKey::F2 => Ok(Self::F2),
            NamedKey::F3 => Ok(Self::F3),
            NamedKey::F4 => Ok(Self::F4),
            NamedKey::F5 => Ok(Self::F5),
            NamedKey::F6 => Ok(Self::F6),
            NamedKey::F7 => Ok(Self::F7),
            NamedKey::F8 => Ok(Self::F8),
            NamedKey::F9 => Ok(Self::F9),
            NamedKey::F10 => Ok(Self::F10),
            NamedKey::F11 => Ok(Self::F11),
            NamedKey::F12 => Ok(Self::F12),
            _ => Err(())
        }
    }
}

impl TryFrom<SmolStr> for Key {
    type Error = ();

    fn try_from(value: SmolStr) -> Result<Self, Self::Error> {
        match value.as_str() {
            "`" => Ok(Self::Backquote),
            "\\" => Ok(Self::Backslash),
            "[" => Ok(Self::BracketLeft),
            "]" => Ok(Self::BracketRight),
            "," => Ok(Self::Comma),
            "0" => Ok(Self::Digit0),
            "1" => Ok(Self::Digit1),
            "2" => Ok(Self::Digit2),
            "3" => Ok(Self::Digit3),
            "4" => Ok(Self::Digit4),
            "5" => Ok(Self::Digit5),
            "6" => Ok(Self::Digit6),
            "7" => Ok(Self::Digit7),
            "8" => Ok(Self::Digit8),
            "9" => Ok(Self::Digit9),
            "=" => Ok(Self::Equal),
            "A" | "a" => Ok(Self::A),
            "B" | "b" => Ok(Self::B),
            "C" | "c" => Ok(Self::C),
            "D" | "d" => Ok(Self::D),
            "E" | "e" => Ok(Self::E),
            "F" | "f" => Ok(Self::F),
            "G" | "g" => Ok(Self::G),
            "H" | "h" => Ok(Self::H),
            "I" | "i" => Ok(Self::I),
            "J" | "j" => Ok(Self::J),
            "K" | "k" => Ok(Self::K),
            "L" | "l" => Ok(Self::L),
            "M" | "m" => Ok(Self::M),
            "N" | "n" => Ok(Self::N),
            "O" | "o" => Ok(Self::O),
            "P" | "p" => Ok(Self::P),
            "Q" | "q" => Ok(Self::Q),
            "R" | "r" => Ok(Self::R),
            "S" | "s" => Ok(Self::S),
            "T" | "t" => Ok(Self::T),
            "U" | "u" => Ok(Self::U),
            "V" | "v" => Ok(Self::V),
            "W" | "w" => Ok(Self::W),
            "X" | "x" => Ok(Self::X),
            "Y" | "y" => Ok(Self::Y),
            "Z" | "z" => Ok(Self::Z),
            "-" => Ok(Self::Minus),
            "+" => Ok(Self::Plus),
            "*" => Ok(Self::Star),
            "." => Ok(Self::Period),
            "'" => Ok(Self::Quote),
            ";" => Ok(Self::Semicolon),
            "/" => Ok(Self::Slash),
            _ => Err(())
        }
    }
}

#[derive(Hash, PartialEq, Eq)]
pub enum KeyboardKey {
    Key(Key),
    Str(SmolStr)
}

impl From<Key> for KeyboardKey {
    fn from(value: Key) -> Self {
        Self::Key(value)
    }
}

impl<T: Into<SmolStr>> From<T> for KeyboardKey {
    fn from(value: T) -> Self {
        Self::Str(value.into())
    } 
}

pub struct Keyboard {
    keys: HashMap<KeyboardKey, ButtonState>,
    text: String,
}

impl Keyboard {
    pub(crate) fn new() -> Self {
        Self {
            keys: HashMap::new(),
            text: String::new()
        }
    }

    pub fn is_pressed(&self, key: impl Into<KeyboardKey>) -> bool {
        self.keys.get(&key.into())
        .is_some_and(|state| matches!(state, ButtonState::Pressed))
    }

    pub fn is_released(&self, key: impl Into<KeyboardKey>) -> bool {
        self.keys.get(&key.into())
        .is_some_and(|state| matches!(state, ButtonState::Released))
    }

    pub(crate) fn update(&mut self, events: &EventsQueue) {
        self.keys.retain(|_, state| matches!(state, ButtonState::Pressed));
        self.text = String::new();
        for event in events.iter() {
            match event {
                Event::KeyboardInput { key, key_str, state } => {
                    if let Some(key) = key {
                        self.keys.insert((*key).into(), *state);
                    }
                    if let Some(key_str) = key_str {
                        self.text += key_str;
                        self.keys.insert((*key_str.clone()).into(), *state);
                    }
                },
                _ => ()
            }
        }
    }
}

