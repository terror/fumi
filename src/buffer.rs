use super::*;

#[derive(Default)]
pub(crate) struct Buffer {
  anchors: BTreeMap<usize, Anchor>,
  history: History,
  next_anchor: usize,
  text: Rope,
}

impl Buffer {
  pub(crate) fn anchor(&mut self, position: usize, is_after: bool) -> usize {
    let id = self.next_anchor;

    self.next_anchor += 1;

    self.anchors.insert(
      id,
      Anchor {
        is_after,
        position: self.clamp(position),
      },
    );

    id
  }

  pub(crate) fn anchored(&self, id: usize) -> Option<usize> {
    self.anchors.get(&id).map(|anchor| anchor.position)
  }

  fn boundaries(&self, line: usize) -> impl DoubleEndedIterator<Item = usize> {
    self
      .line(line)
      .graphemes(true)
      .scan(0, |position, grapheme| {
        *position += grapheme.chars().count();
        Some(*position)
      })
      .collect::<Vec<usize>>()
      .into_iter()
  }

  pub(crate) fn checkpoint(&mut self) {
    self.history.checkpoint();
  }

  fn clamp(&self, position: usize) -> usize {
    position.min(self.length())
  }

  pub(crate) fn column(&self, position: usize) -> usize {
    let start = self.line_start(self.line_of(position));

    functions::width(&self.slice(start, position))
  }

  fn edit(&mut self, edit: &Edit) {
    let Edit {
      inserted,
      position,
      removed,
    } = edit;

    self
      .text
      .remove(*position..position + removed.chars().count());

    self.text.insert(*position, inserted);

    for anchor in self.anchors.values_mut() {
      *anchor = anchor.shift(edit);
    }
  }

  pub(crate) fn find(&self, text: &str, position: usize) -> Option<usize> {
    let rest = self.text.slice(self.clamp(position)..).to_string();

    let offset = rest.find(text)?;

    Some(self.clamp(position) + rest[..offset].chars().count())
  }

  pub(crate) fn find_back(&self, text: &str, position: usize) -> Option<usize> {
    let start = self.text.slice(..self.clamp(position)).to_string();

    start
      .rfind(text)
      .map(|offset| start[..offset].chars().count())
  }

  pub(crate) fn is_changed(&self) -> bool {
    self.history.is_changed()
  }

  pub(crate) fn length(&self) -> usize {
    self.text.len_chars()
  }

  pub(crate) fn line(&self, line: usize) -> String {
    self.slice(self.line_start(line), self.line_end(line))
  }

  pub(crate) fn line_count(&self) -> usize {
    self.text.len_lines()
  }

  pub(crate) fn line_end(&self, line: usize) -> usize {
    let start = self.line_start(line);

    let Some(text) = self.text.get_line(line) else {
      return start;
    };

    let ending = text
      .chars_at(text.len_chars())
      .reversed()
      .take(2)
      .enumerate()
      .take_while(|(index, character)| match index {
        0 => *character == '\n',
        _ => *character == '\r',
      })
      .count();

    start + text.len_chars() - ending
  }

  pub(crate) fn line_of(&self, position: usize) -> usize {
    self.text.char_to_line(self.clamp(position))
  }

  pub(crate) fn line_start(&self, line: usize) -> usize {
    self.text.line_to_char(line.min(self.line_count()))
  }

  pub(crate) fn new(text: &str) -> Self {
    Self {
      text: Rope::from_str(text),
      ..Self::default()
    }
  }

  pub(crate) fn next(&self, position: usize) -> usize {
    let line = self.line_of(position);

    let (start, end) = (self.line_start(line), self.line_end(line));

    if position >= end {
      return self.line_start(line + 1).min(self.length());
    }

    start
      + self
        .boundaries(line)
        .find(|boundary| start + boundary > position)
        .unwrap_or(end - start)
  }

  pub(crate) fn position(&self, line: usize, column: usize) -> usize {
    let line = line.min(self.line_count() - 1);

    let text = self.line(line);

    let start = self.line_start(line);

    self
      .boundaries(line)
      .take_while(|boundary| {
        functions::width(&text.chars().take(*boundary).collect::<String>())
          <= column
      })
      .last()
      .map_or(start, |boundary| start + boundary)
  }

  pub(crate) fn previous(&self, position: usize) -> usize {
    let line = self.line_of(position);

    let start = self.line_start(line);

    if position <= start {
      return line.checked_sub(1).map_or(0, |line| self.line_end(line));
    }

    self
      .boundaries(line)
      .take_while(|boundary| start + boundary < position)
      .last()
      .map_or(start, |boundary| start + boundary)
  }

  pub(crate) fn redo(&mut self) -> Option<usize> {
    let edits = self.history.redo()?;

    for edit in &edits {
      self.edit(edit);
    }

    edits.last().map(Edit::end)
  }

  pub(crate) fn release(&mut self, id: usize) {
    self.anchors.remove(&id);
  }

  pub(crate) fn replace(
    &mut self,
    start: usize,
    end: usize,
    text: &str,
  ) -> usize {
    let end = self.clamp(end);

    let edit = Edit {
      inserted: text.into(),
      position: start.min(end),
      removed: self.slice(start, end),
    };

    self.edit(&edit);

    let position = edit.end();

    if !edit.is_empty() {
      self.history.push(edit);
    }

    position
  }

  pub(crate) fn save(&mut self) {
    self.history.save();
  }

  pub(crate) fn slice(&self, start: usize, end: usize) -> String {
    let end = self.clamp(end);

    self.text.slice(start.min(end)..end).to_string()
  }

  pub(crate) fn undo(&mut self) -> Option<usize> {
    let edits = self
      .history
      .undo()?
      .iter()
      .rev()
      .map(Edit::inverse)
      .collect::<Vec<Edit>>();

    for edit in &edits {
      self.edit(edit);
    }

    edits.last().map(Edit::end)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn anchors() {
    let mut buffer = Buffer::new("foo bar");

    let id = buffer.anchor(4, false);

    buffer.replace(0, 3, "x");

    assert_eq!(buffer.anchored(id), Some(2));

    buffer.undo();

    assert_eq!(buffer.anchored(id), Some(4));

    buffer.release(id);

    assert_eq!(buffer.anchored(id), None);
    assert_eq!(buffer.anchor(9, false), 1);
    assert_eq!(buffer.anchored(1), Some(7));
  }

  #[test]
  fn boundaries() {
    #[track_caller]
    fn case(text: &str, expected: &[usize]) {
      let buffer = Buffer::new(text);

      let forward = iter::successors(Some(0), |position| {
        (*position < buffer.length()).then(|| buffer.next(*position))
      })
      .collect::<Vec<usize>>();

      let mut backward = iter::successors(Some(buffer.length()), |position| {
        (*position > 0).then(|| buffer.previous(*position))
      })
      .collect::<Vec<usize>>();

      backward.reverse();

      assert_eq!(forward, expected);
      assert_eq!(backward, expected);
    }

    case("", &[0]);
    case("ab", &[0, 1, 2]);
    case("a\nb\n", &[0, 1, 2, 3, 4]);
    case("a\r\n\r\nb", &[0, 1, 3, 5, 6]);
    case("e\u{301}x\n", &[0, 2, 3, 4]);
  }

  #[test]
  fn columns() {
    let buffer = Buffer::new("a\tb\n漢字\n");

    assert_eq!(buffer.column(2), 4);
    assert_eq!(buffer.column(5), 2);
    assert_eq!(buffer.position(0, 3), 1);
    assert_eq!(buffer.position(0, 4), 2);
    assert_eq!(buffer.position(1, 3), 5);
    assert_eq!(buffer.position(9, 9), 7);
  }

  #[test]
  fn finding() {
    let buffer = Buffer::new("é foo foo");

    assert_eq!(buffer.find("foo", 0), Some(2));
    assert_eq!(buffer.find("foo", 3), Some(6));
    assert_eq!(buffer.find("foo", 7), None);
    assert_eq!(buffer.find_back("foo", 9), Some(6));
    assert_eq!(buffer.find_back("foo", 6), Some(2));
    assert_eq!(buffer.find_back("foo", 2), None);
  }

  #[test]
  fn lines() {
    let buffer = Buffer::new("foo\r\nbar\n\r");

    assert_eq!(buffer.line_count(), 3);
    assert_eq!(buffer.line(0), "foo");
    assert_eq!(buffer.line(1), "bar");
    assert_eq!(buffer.line(2), "\r");
    assert_eq!(buffer.line(3), "");
    assert_eq!(buffer.line_of(5), 1);
    assert_eq!(buffer.line_of(99), 2);
  }

  #[test]
  fn undo() {
    let mut buffer = Buffer::new("foo");

    assert_eq!(buffer.undo(), None);
    assert!(!buffer.is_changed());

    assert_eq!(buffer.replace(3, 3, "b"), 4);
    assert_eq!(buffer.replace(4, 4, "ar"), 6);

    buffer.checkpoint();

    assert_eq!(buffer.replace(0, 3, ""), 0);

    buffer.save();

    assert_eq!(buffer.slice(0, 9), "bar");
    assert!(!buffer.is_changed());

    assert_eq!(buffer.undo(), Some(3));
    assert_eq!(buffer.slice(0, 9), "foobar");
    assert!(buffer.is_changed());

    assert_eq!(buffer.undo(), Some(3));
    assert_eq!(buffer.slice(0, 9), "foo");

    assert_eq!(buffer.redo(), Some(6));
    assert_eq!(buffer.redo(), Some(0));
    assert_eq!(buffer.redo(), None);
    assert!(!buffer.is_changed());

    buffer.undo();
    buffer.replace(0, 0, "x");

    assert_eq!(buffer.redo(), None);
    assert!(buffer.is_changed());
  }
}
