use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Key {
  pub(crate) name: String,
  pub(crate) text: Option<String>,
}

impl Key {
  pub(crate) fn new(event: KeyEvent) -> Option<Self> {
    let KeyEvent {
      code, modifiers, ..
    } = event;

    let (name, is_text) = match code {
      KeyCode::Backspace => ("backspace".into(), false),
      KeyCode::Char(' ') => ("space".into(), true),
      KeyCode::Char(character) => (character.to_string(), true),
      KeyCode::Delete => ("delete".into(), false),
      KeyCode::Down => ("down".into(), false),
      KeyCode::End => ("end".into(), false),
      KeyCode::Enter => ("enter".into(), false),
      KeyCode::Esc => ("escape".into(), false),
      KeyCode::F(number) => (format!("f{number}"), false),
      KeyCode::Home => ("home".into(), false),
      KeyCode::Insert => ("insert".into(), false),
      KeyCode::Left => ("left".into(), false),
      KeyCode::PageDown => ("page-down".into(), false),
      KeyCode::PageUp => ("page-up".into(), false),
      KeyCode::Right => ("right".into(), false),
      KeyCode::BackTab | KeyCode::Tab => ("tab".into(), false),
      KeyCode::Up => ("up".into(), false),
      _ => return None,
    };

    let prefixes = [
      (KeyModifiers::CONTROL, "ctrl-"),
      (KeyModifiers::ALT, "alt-"),
      (KeyModifiers::SUPER, "super-"),
    ];

    let shift = (code == KeyCode::BackTab
      || !is_text && modifiers.contains(KeyModifiers::SHIFT))
    .then_some("shift-");

    let prefix = prefixes
      .into_iter()
      .filter(|(modifier, _)| modifiers.contains(*modifier))
      .map(|(_, prefix)| prefix)
      .chain(shift)
      .collect::<String>();

    let text = match code {
      KeyCode::Char(character) if prefix.is_empty() => {
        Some(character.to_string())
      }
      _ => None,
    };

    Some(Self {
      name: format!("{prefix}{name}"),
      text,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn names() {
    #[track_caller]
    fn case(
      code: KeyCode,
      modifiers: KeyModifiers,
      name: &str,
      text: Option<&str>,
    ) {
      assert_eq!(
        Key::new(KeyEvent::new(code, modifiers)),
        Some(Key {
          name: name.into(),
          text: text.map(Into::into),
        })
      );
    }

    let (control, shift) = (KeyModifiers::CONTROL, KeyModifiers::SHIFT);

    case(KeyCode::Char('a'), KeyModifiers::NONE, "a", Some("a"));
    case(KeyCode::Char('A'), shift, "A", Some("A"));
    case(KeyCode::Char(' '), KeyModifiers::NONE, "space", Some(" "));
    case(KeyCode::Char(' '), control, "ctrl-space", None);
    case(
      KeyCode::Char('x'),
      control | KeyModifiers::ALT,
      "ctrl-alt-x",
      None,
    );
    case(KeyCode::Up, shift, "shift-up", None);
    case(KeyCode::BackTab, shift, "shift-tab", None);
    case(KeyCode::F(5), KeyModifiers::NONE, "f5", None);

    assert_eq!(Key::new(KeyEvent::from(KeyCode::CapsLock)), None);
  }
}
