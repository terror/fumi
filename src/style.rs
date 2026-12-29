use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Style {
  pub(crate) attributes: Attributes,
  pub(crate) background: Option<Color>,
  pub(crate) color: Option<Color>,
}

impl Style {
  const COLORS: [&str; 8] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
  ];

  fn color(name: &str) -> Result<Color, String> {
    let invalid = || format!("`{name}` is not a color or a style");

    if let Some(digits) = name.strip_prefix('#') {
      let value = u32::from_str_radix(digits, 16)
        .ok()
        .filter(|_| digits.len() == 6)
        .ok_or_else(invalid)?;

      let [_, r, g, b] = value.to_be_bytes();

      return Ok(Color::Rgb { b, g, r });
    }

    let (offset, base) = name
      .strip_prefix("bright-")
      .map_or((0, name), |base| (8, base));

    (0..)
      .zip(Self::COLORS)
      .find(|(_, color)| *color == base)
      .map(|(index, _)| Color::AnsiValue(offset + index))
      .ok_or_else(invalid)
  }

  pub(crate) fn content(self) -> ContentStyle {
    ContentStyle {
      attributes: self.attributes,
      background_color: self.background,
      foreground_color: self.color,
      underline_color: None,
    }
  }
}

impl FromStr for Style {
  type Err = String;

  fn from_str(text: &str) -> Result<Self, Self::Err> {
    let mut style = Self::default();

    let mut words = text.split_whitespace();

    while let Some(word) = words.next() {
      match word {
        "bold" => style.attributes.set(Attribute::Bold),
        "italic" => style.attributes.set(Attribute::Italic),
        "on" => {
          let name = words.next().ok_or("expected a color after `on`")?;

          style.background = Some(Self::color(name)?);
        }
        "reverse" => style.attributes.set(Attribute::Reverse),
        "underline" => style.attributes.set(Attribute::Underlined),
        name => style.color = Some(Self::color(name)?),
      }
    }

    Ok(style)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(text: &str, expected: Result<Style, &str>) {
      assert_eq!(text.parse::<Style>(), expected.map_err(Into::into));
    }

    case("", Ok(Style::default()));

    case(
      "bold bright-red on #102030",
      Ok(Style {
        attributes: Attribute::Bold.into(),
        background: Some(Color::Rgb {
          b: 0x30,
          g: 0x20,
          r: 0x10,
        }),
        color: Some(Color::AnsiValue(9)),
      }),
    );

    case("foo", Err("`foo` is not a color or a style"));
    case("#12", Err("`#12` is not a color or a style"));
    case("on", Err("expected a color after `on`"));
  }
}
