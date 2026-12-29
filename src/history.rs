use super::*;

pub(crate) struct History {
  done: Vec<Vec<Edit>>,
  is_open: bool,
  saved: Option<usize>,
  undone: Vec<Vec<Edit>>,
}

impl Default for History {
  fn default() -> Self {
    Self {
      done: Vec::new(),
      is_open: false,
      saved: Some(0),
      undone: Vec::new(),
    }
  }
}

impl History {
  pub(crate) fn checkpoint(&mut self) {
    self.is_open = false;
  }

  pub(crate) fn is_changed(&self) -> bool {
    self.saved != Some(self.done.len())
  }

  pub(crate) fn push(&mut self, edit: Edit) {
    self.undone.clear();

    if let Some(edits) = self.done.last_mut().filter(|_| self.is_open) {
      edits.push(edit);
      return;
    }

    if self.saved.is_some_and(|saved| saved > self.done.len()) {
      self.saved = None;
    }

    self.done.push(vec![edit]);

    self.is_open = true;
  }

  pub(crate) fn redo(&mut self) -> Option<Vec<Edit>> {
    let edits = self.undone.pop()?;

    self.is_open = false;

    self.done.push(edits.clone());

    Some(edits)
  }

  pub(crate) fn save(&mut self) {
    self.is_open = false;

    self.saved = Some(self.done.len());
  }

  pub(crate) fn undo(&mut self) -> Option<Vec<Edit>> {
    let edits = self.done.pop()?;

    self.is_open = false;

    self.undone.push(edits.clone());

    Some(edits)
  }
}
