use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Screen {
  cells: Vec<Glyph>,
  cursor: Option<(usize, usize)>,
  region: Region,
  width: usize,
}

impl Screen {
  pub(crate) fn clip(&mut self, region: Region) {
    self.region = region;
  }

  fn index(&self, x: i64, y: i64) -> Option<usize> {
    let (x, y) = self
      .region
      .absolute(x, y)
      .filter(|(x, _)| *x < self.width)?;

    let index = y * self.width + x;

    (index < self.cells.len()).then_some(index)
  }

  pub(crate) fn new(width: usize, height: usize) -> Self {
    Self {
      cells: vec![Glyph::default(); width * height],
      cursor: None,
      region: Region::new(width, height),
      width,
    }
  }

  pub(crate) fn paint(
    &self,
    previous: &Self,
    output: &mut impl Write,
  ) -> io::Result<()> {
    queue!(output, cursor::Hide)?;

    let is_resized =
      (self.width, self.cells.len()) != (previous.width, previous.cells.len());

    if is_resized {
      queue!(output, terminal::Clear(terminal::ClearType::All))?;
    }

    let mut next = None;

    for (index, cell) in self.cells.iter().enumerate() {
      let is_same = if is_resized {
        *cell == Glyph::default()
      } else {
        *cell == previous.cells[index]
      };

      if is_same || cell.text.is_empty() {
        continue;
      }

      if next != Some(index) {
        queue!(output, Self::to(index % self.width, index / self.width))?;
      }

      queue!(
        output,
        PrintStyledContent(cell.style.content().apply(&cell.text))
      )?;

      next = Some(index + cell.text.width().max(1))
        .filter(|next| next % self.width != 0);
    }

    if let Some((x, y)) = self.cursor {
      queue!(output, Self::to(x, y), cursor::Show)?;
    }

    output.flush()
  }

  pub(crate) fn place_cursor(&mut self, x: i64, y: i64) {
    self.cursor = self
      .index(x, y)
      .map(|index| (index % self.width, index / self.width));
  }

  pub(crate) fn put(
    &mut self,
    (x, y): (i64, i64),
    origin: i64,
    text: &str,
    style: Style,
  ) -> i64 {
    let mut column = usize::try_from(x - origin).unwrap_or_default();

    for grapheme in text.graphemes(true) {
      let width = functions::advance(column, grapheme);

      let text = match grapheme {
        "\t" => " ",
        _ if grapheme.chars().any(char::is_control) => "\u{fffd}",
        _ => grapheme,
      };

      for offset in 0..width {
        let x = origin + to_i64(column + offset);

        let is_cut = self.index(origin + to_i64(column), y).is_none()
          || self.index(origin + to_i64(column + width) - 1, y).is_none();

        let text = if grapheme == "\t" || is_cut {
          " "
        } else if offset == 0 {
          text
        } else {
          ""
        };

        if let Some(index) = self.index(x, y) {
          self.cells[index] = Glyph {
            style,
            text: text.into(),
          };
        }
      }

      column += width;
    }

    origin + to_i64(column)
  }

  fn to(x: usize, y: usize) -> cursor::MoveTo {
    let [x, y] = [x, y].map(|value| u16::try_from(value).unwrap_or(u16::MAX));

    cursor::MoveTo(x, y)
  }
}

impl Display for Screen {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for row in self.cells.chunks(self.width.max(1)) {
      let row = row
        .iter()
        .map(|cell| cell.text.as_str())
        .collect::<String>();

      writeln!(f, "{}", row.trim_end())?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn clip() {
    let mut screen = Screen::new(6, 3);

    screen.clip(Region {
      height: 1,
      width: 3,
      x: 2,
      y: 1,
    });

    for (x, y) in [(-1, 0), (0, 1), (0, -1)] {
      screen.put((x, y), x, "abcde", Style::default());
    }

    screen.place_cursor(1, 0);

    assert_eq!(screen.to_string(), "\n  bcd\n\n");
    assert_eq!(screen.cursor, Some((3, 1)));

    screen.place_cursor(3, 0);

    assert_eq!(screen.cursor, None);
  }

  #[test]
  fn paint() {
    let previous = Screen::new(4, 2);

    let mut screen = previous.clone();

    screen.put((1, 0), 1, "ab", Style::default());
    screen.put((3, 1), 3, "c", Style::default());
    screen.place_cursor(2, 1);

    let mut output = Vec::new();

    screen.paint(&previous, &mut output).unwrap();

    assert_eq!(
      str::from_utf8(&output).unwrap(),
      "\x1b[?25l\x1b[1;2Hab\x1b[2;4Hc\x1b[2;3H\x1b[?25h"
    );

    let mut output = Vec::new();

    screen.paint(&Screen::default(), &mut output).unwrap();

    assert_eq!(
      str::from_utf8(&output).unwrap(),
      "\x1b[?25l\x1b[2J\x1b[1;2Hab\x1b[2;4Hc\x1b[2;3H\x1b[?25h"
    );
  }

  #[test]
  fn put() {
    #[track_caller]
    fn case(x: i64, text: &str, end: i64, expected: &str) {
      let mut screen = Screen::new(6, 1);

      assert_eq!(screen.put((x, 0), 0, text, Style::default()), end);
      assert_eq!(screen.to_string(), expected);
    }

    case(0, "foo", 3, "foo\n");
    case(4, "foo", 7, "    fo\n");
    case(1, "\tx", 5, "    x\n");
    case(0, "漢x", 3, "漢x\n");
    case(5, "漢", 7, "\n");
    case(0, "\u{1b}", 1, "\u{fffd}\n");

    let mut screen = Screen::new(3, 1);

    screen.put((-2, 0), -2, "abcd", Style::default());

    assert_eq!(screen.to_string(), "cd\n");
  }
}
