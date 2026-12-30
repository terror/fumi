use super::*;

#[derive(Clone, Default)]
pub(crate) struct Buffers {
  buffers: Rc<RefCell<BTreeMap<usize, Buffer>>>,
  next: Rc<Cell<usize>>,
}

impl Buffers {
  fn close(&self, id: usize) {
    self.buffers.borrow_mut().remove(&id);
  }

  fn create(&self, text: &str) -> usize {
    let id = self.next.get();

    self.next.set(id + 1);

    self.buffers.borrow_mut().insert(id, Buffer::new(text));

    id
  }

  pub(crate) fn package(&self) -> Package {
    let [
      anchor,
      anchored,
      changed,
      checkpoint,
      close,
      column,
      create,
      find,
      find_back,
      length,
      line,
      line_count,
      line_end,
      line_of,
      line_start,
      next,
      position,
      previous,
      redo,
      release,
      replace,
      save,
      slice,
      undo,
    ] = [(); 24].map(|()| self.clone());

    Package::new("fumi/buffer", include_str!("../lisp/fumi/buffer.fy"))
      .function(
        "buffer-anchor",
        move |id: usize, position: usize, is_after: bool| {
          anchor.with(id, |buffer| buffer.anchor(position, is_after))
        },
      )
      .function("buffer-anchored", move |id: usize, anchor: usize| {
        anchored.with(id, |buffer| buffer.anchored(anchor))
      })
      .function("buffer-changed", move |id: usize| {
        changed.with(id, |buffer| buffer.is_changed())
      })
      .function("buffer-checkpoint", move |id: usize| {
        checkpoint.with(id, Buffer::checkpoint)
      })
      .function("buffer-close", move |id: usize| close.close(id))
      .function("buffer-column", move |id: usize, position: usize| {
        column.with(id, |buffer| buffer.column(position))
      })
      .function("buffer-create", move |text: String| create.create(&text))
      .function(
        "buffer-find",
        move |id: usize, text: String, position: usize| {
          find.with(id, |buffer| buffer.find(&text, position))
        },
      )
      .function(
        "buffer-find-back",
        move |id: usize, text: String, position: usize| {
          find_back.with(id, |buffer| buffer.find_back(&text, position))
        },
      )
      .function("buffer-length", move |id: usize| {
        length.with(id, |buffer| buffer.length())
      })
      .function("buffer-line", move |id: usize, number: usize| {
        line.with(id, |buffer| buffer.line(number))
      })
      .function("buffer-line-count", move |id: usize| {
        line_count.with(id, |buffer| buffer.line_count())
      })
      .function("buffer-line-end", move |id: usize, line: usize| {
        line_end.with(id, |buffer| buffer.line_end(line))
      })
      .function("buffer-line-of", move |id: usize, position: usize| {
        line_of.with(id, |buffer| buffer.line_of(position))
      })
      .function("buffer-line-start", move |id: usize, line: usize| {
        line_start.with(id, |buffer| buffer.line_start(line))
      })
      .function("buffer-next", move |id: usize, position: usize| {
        next.with(id, |buffer| buffer.next(position))
      })
      .function(
        "buffer-position",
        move |id: usize, line: usize, column: usize| {
          position.with(id, |buffer| buffer.position(line, column))
        },
      )
      .function("buffer-previous", move |id: usize, position: usize| {
        previous.with(id, |buffer| buffer.previous(position))
      })
      .function("buffer-redo", move |id: usize| redo.with(id, Buffer::redo))
      .function("buffer-release", move |id: usize, anchor: usize| {
        release.release(id, anchor);
      })
      .function(
        "buffer-replace",
        move |id: usize, start: usize, end: usize, text: String| {
          replace.with(id, |buffer| buffer.replace(start, end, &text))
        },
      )
      .function("buffer-save", move |id: usize| save.with(id, Buffer::save))
      .function(
        "buffer-slice",
        move |id: usize, start: usize, end: usize| {
          slice.with(id, |buffer| buffer.slice(start, end))
        },
      )
      .function("buffer-undo", move |id: usize| undo.with(id, Buffer::undo))
  }

  fn release(&self, id: usize, anchor: usize) {
    if let Some(buffer) = self.buffers.borrow_mut().get_mut(&id) {
      buffer.release(anchor);
    }
  }

  fn with<T>(
    &self,
    id: usize,
    use_buffer: impl FnOnce(&mut Buffer) -> T,
  ) -> Result<T, String> {
    self
      .buffers
      .borrow_mut()
      .get_mut(&id)
      .map(use_buffer)
      .ok_or_else(|| format!("there is no buffer {id}"))
  }
}
