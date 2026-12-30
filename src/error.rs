use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(transparent)]
  Live {
    backtrace: Option<Backtrace>,
    source: fy::live::Error,
  },
  #[snafu(transparent)]
  Script {
    backtrace: Option<Backtrace>,
    source: fy::Error,
  },
  #[snafu(display("failed to use the terminal"))]
  Terminal {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
}
