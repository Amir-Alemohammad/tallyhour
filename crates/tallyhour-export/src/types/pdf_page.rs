use crate::constants::{
    INK_BAR, INK_EXTRA, INK_FAINT, INK_MISSING, INK_MUTED, INK_RULE, INK_STRONG, INK_TEXT,
    SMALL_SIZE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Regular,
    Bold,
}

/// The colors of the printed page (mockup).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Text,
    Muted,
    Faint,
    Rule,
    Strong,
    Extra,
    Missing,
    Bar,
}

impl Ink {
    /// Red, green and blue of the ink.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Ink::Text => INK_TEXT,
            Ink::Muted => INK_MUTED,
            Ink::Faint => INK_FAINT,
            Ink::Rule => INK_RULE,
            Ink::Strong => INK_STRONG,
            Ink::Extra => INK_EXTRA,
            Ink::Missing => INK_MISSING,
            Ink::Bar => INK_BAR,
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

impl TextStyle {
    /// Section titles and column headers: small, bold, muted; printed uppercase.
    pub fn label() -> TextStyle {
        TextStyle {
            size: SMALL_SIZE,
            weight: FontWeight::Bold,
            ink: Ink::Muted,
        }
    }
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

/// A horizontal line from `x1` to `x2` at `y`, `width` points thick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedRule {
    pub x1: f32,
    pub x2: f32,
    pub y: f32,
    pub ink: Ink,
    pub width: f32,
}

/// A filled rectangle with its top-left corner at `x`, `y`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub ink: Ink,
}

/// Everything placed on one A4 page.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LaidPage {
    pub texts: Vec<PlacedText>,
    pub rules: Vec<PlacedRule>,
    pub boxes: Vec<PlacedBox>,
}
