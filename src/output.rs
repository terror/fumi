use super::*;

#[derive(Clone, Default)]
pub(crate) struct Output(Rc<RefCell<Vec<u8>>>);

impl Output {
  pub(crate) fn take(&self) -> Option<String> {
    let bytes = self.0.take();

    let text = str::from_utf8(&bytes).unwrap().trim_end();

    (!text.is_empty()).then(|| text.into())
  }
}

impl Write for Output {
  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }

  fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
    self.0.borrow_mut().extend_from_slice(buffer);

    Ok(buffer.len())
  }
}
