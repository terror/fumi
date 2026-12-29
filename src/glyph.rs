use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Glyph {
  pub(crate) style: Style,
  pub(crate) text: String,
}

impl Default for Glyph {
  fn default() -> Self {
    Self {
      style: Style::default(),
      text: " ".into(),
    }
  }
}
