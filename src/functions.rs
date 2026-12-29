use super::*;

const TAB: usize = 4;

pub(crate) fn advance(column: usize, grapheme: &str) -> usize {
  if grapheme == "\t" {
    TAB - column % TAB
  } else {
    grapheme.width().max(1)
  }
}

pub fn run() -> ExitCode {
  match Arguments::parse().run() {
    Err(error) => {
      eprintln!("error: {error}");

      for cause in error.iter_chain().skip(1) {
        eprintln!("  because: {cause}");
      }

      ExitCode::FAILURE
    }
    Ok(()) => ExitCode::SUCCESS,
  }
}

pub(crate) fn to_i64(value: usize) -> i64 {
  i64::try_from(value).unwrap_or(i64::MAX)
}

pub(crate) fn width(text: &str) -> usize {
  text
    .graphemes(true)
    .fold(0, |column, grapheme| column + advance(column, grapheme))
}
