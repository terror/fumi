#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Edit {
  pub(crate) inserted: String,
  pub(crate) position: usize,
  pub(crate) removed: String,
}

impl Edit {
  pub(crate) fn end(&self) -> usize {
    self.position + self.inserted.chars().count()
  }

  pub(crate) fn inverse(&self) -> Self {
    Self {
      inserted: self.removed.clone(),
      position: self.position,
      removed: self.inserted.clone(),
    }
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.inserted.is_empty() && self.removed.is_empty()
  }

  pub(crate) fn shift(&self, position: usize) -> usize {
    let end = self.position + self.removed.chars().count();

    if position <= self.position {
      position
    } else if position < end {
      self.position
    } else {
      position - end + self.end()
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn shift() {
    #[track_caller]
    fn case(removed: &str, inserted: &str, position: usize, expected: usize) {
      let edit = Edit {
        inserted: inserted.into(),
        position: 2,
        removed: removed.into(),
      };

      assert_eq!(edit.shift(position), expected);
    }

    case("", "foo", 1, 1);
    case("", "foo", 2, 2);
    case("", "foo", 3, 6);
    case("foo", "", 4, 2);
    case("foo", "", 5, 2);
    case("foo", "é", 6, 4);
  }
}
