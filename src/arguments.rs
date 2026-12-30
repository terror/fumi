use super::*;

#[derive(Parser)]
#[command(about, version)]
pub(crate) struct Arguments {
  #[arg(help = "Load `init.fy` from <FOLDER>", long, value_name = "FOLDER")]
  config: Option<Utf8PathBuf>,
  #[arg(
    help = "Let `fy attach <FILE>` reach the editor while it runs",
    long,
    value_name = "FILE"
  )]
  live: Option<Utf8PathBuf>,
  #[arg(help = "Open <PATH>", value_name = "PATH")]
  paths: Vec<Utf8PathBuf>,
}

impl Arguments {
  fn config(&self) -> Option<Utf8PathBuf> {
    self.config.clone().or_else(|| {
      Utf8PathBuf::from_path_buf(env::home_dir()?.join(".config/fumi")).ok()
    })
  }

  pub(crate) fn run(self) -> Result {
    let mut session = Session::new(self.config())?;

    if let Some(path) = &self.live {
      session.attach(path)?;
    }

    session.open(&self.paths);

    let mut tty = Tty::new().context(error::Terminal)?;

    while !session.is_finished() {
      let size = terminal::size().context(error::Terminal)?;

      tty
        .draw(session.draw(size.0.into(), size.1.into()))
        .context(error::Terminal)?;

      if (self.live.is_some() || session.is_waiting())
        && !event::poll(TICK).context(error::Terminal)?
      {
        session.tick();
        continue;
      }

      loop {
        match event::read().context(error::Terminal)? {
          Event::Key(event) if event.kind != KeyEventKind::Release => {
            if let Some(key) = Key::new(event) {
              session.key(&key);
            }
          }
          Event::Paste(text) => session.paste(&text),
          _ => {}
        }

        if session.is_finished()
          || !event::poll(Duration::ZERO).context(error::Terminal)?
        {
          break;
        }
      }
    }

    Ok(())
  }
}
