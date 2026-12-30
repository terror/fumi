use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Region {
  pub(crate) height: i64,
  pub(crate) width: i64,
  pub(crate) x: i64,
  pub(crate) y: i64,
}

impl Region {
  pub(crate) fn absolute(&self, x: i64, y: i64) -> Option<(usize, usize)> {
    if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
      return None;
    }

    Some((
      usize::try_from(self.x + x).ok()?,
      usize::try_from(self.y + y).ok()?,
    ))
  }

  pub(crate) fn new(width: usize, height: usize) -> Self {
    Self {
      height: to_i64(height),
      width: to_i64(width),
      x: 0,
      y: 0,
    }
  }
}
