use super::*;

pub(crate) struct Tty {
  output: io::Stdout,
  screen: Screen,
}

impl Drop for Tty {
  fn drop(&mut self) {
    let _ = execute!(
      self.output,
      event::DisableBracketedPaste,
      cursor::Show,
      terminal::LeaveAlternateScreen
    );

    let _ = terminal::disable_raw_mode();
  }
}

impl Tty {
  pub(crate) fn draw(&mut self, screen: Screen) -> io::Result<()> {
    if screen != self.screen {
      screen.paint(&self.screen, &mut self.output)?;

      self.screen = screen;
    }

    Ok(())
  }

  pub(crate) fn new() -> io::Result<Self> {
    terminal::enable_raw_mode()?;

    let mut tty = Self {
      output: io::stdout(),
      screen: Screen::default(),
    };

    execute!(
      tty.output,
      terminal::EnterAlternateScreen,
      event::EnableBracketedPaste
    )?;

    Ok(tty)
  }
}
