use {
  anchor::Anchor,
  arguments::Arguments,
  buffer::Buffer,
  buffers::Buffers,
  camino::{Utf8Path, Utf8PathBuf},
  clap::Parser,
  crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Attribute, Attributes, Color, ContentStyle, PrintStyledContent},
    terminal,
  },
  edit::Edit,
  error::Error,
  functions::to_i64,
  fy::{Handle, Package, Vm, library},
  glyph::Glyph,
  history::History,
  key::Key,
  output::Output,
  region::Region,
  ropey::Rope,
  screen::Screen,
  session::Session,
  snafu::{Backtrace, ErrorCompat, ResultExt, Snafu},
  std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    env,
    fmt::{self, Display, Formatter},
    fs,
    io::{self, Write},
    process::ExitCode,
    rc::Rc,
    str::{self, FromStr},
    time::Duration,
  },
  style::Style,
  tty::Tty,
  unicode_segmentation::UnicodeSegmentation,
  unicode_width::UnicodeWidthStr,
};

mod anchor;
mod arguments;
mod buffer;
mod buffers;
mod edit;
mod error;
mod functions;
mod glyph;
mod history;
mod key;
mod output;
mod region;
mod screen;
mod session;
mod style;
mod tty;

pub use functions::run;

#[cfg(test)]
use std::iter;

const TICK: Duration = Duration::from_millis(50);

type Result<T = (), E = Error> = std::result::Result<T, E>;
