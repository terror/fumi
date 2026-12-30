use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Anchor {
  pub(crate) is_after: bool,
  pub(crate) position: usize,
}

impl Anchor {
  pub(crate) fn shift(self, edit: &Edit) -> Self {
    let end = edit.position + edit.removed.chars().count();

    let is_pushed = self.is_after && self.position == end;

    let position = if self.position <= edit.position && !is_pushed {
      self.position
    } else if self.position < end {
      edit.position
    } else {
      self.position - end + edit.end()
    };

    Self { position, ..self }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn shift() {
    #[track_caller]
    fn case(
      removed: &str,
      inserted: &str,
      position: usize,
      expected: [usize; 2],
    ) {
      let edit = Edit {
        inserted: inserted.into(),
        position: 2,
        removed: removed.into(),
      };

      let actual = [false, true]
        .map(|is_after| Anchor { is_after, position }.shift(&edit).position);

      assert_eq!(actual, expected);
    }

    case("", "foo", 1, [1, 1]);
    case("", "foo", 2, [2, 5]);
    case("", "foo", 3, [6, 6]);
    case("foo", "", 2, [2, 2]);
    case("foo", "", 4, [2, 2]);
    case("foo", "", 5, [2, 2]);
    case("foo", "é", 6, [4, 4]);
  }
}
