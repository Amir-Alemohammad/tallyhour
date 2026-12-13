use crate::constants::{INK_FAINT, INK_MUTED, INK_RULE, INK_TEXT};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Regular,
    Bold,
}

/// The four colors of the printed page (mockup).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Text,
    Muted,
    Faint,
    Rule,
}

impl Ink {
    /// Red, green and blue of the ink.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Ink::Text => INK_TEXT,
            Ink::Muted => INK_MUTED,
            Ink::Faint => INK_FAINT,
            Ink::Rule => INK_RULE,
        }
    }
}

/// Size, weight and ink of a run of text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub weight: FontWeight,
    pub ink: Ink,
}

/// One line of text in points from the top-left corner; `y` is the baseline.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedText {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub weight: FontWeight,
    pub ink: Ink,
    pub text: String,
}

impl PlacedText {
    pub fn new(x: f32, y: f32, style: TextStyle, text: String) -> PlacedText {
        PlacedText {
            x,
            y,
            size: style.size,
            weight: style.weight,
            ink: style.ink,
            text,
        }
    }
}

/// A horizontal hairline from `x1` to `x2` at `y`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedRule {
    pub x1: f32,
    pub x2: f32,
    pub y: f32,
    pub ink: Ink,
}

/// Everything placed on one A4 page.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LaidPage {
    pub texts: Vec<PlacedText>,
    pub rules: Vec<PlacedRule>,
}
