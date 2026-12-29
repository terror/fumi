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
}
