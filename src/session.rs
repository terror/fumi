use super::*;

const SCRIPTS: &[(&str, &str)] = &[
  ("fumi/commands", include_str!("../lisp/fumi/commands.fy")),
  ("fumi/edit", include_str!("../lisp/fumi/edit.fy")),
  ("fumi/editor", include_str!("../lisp/fumi/editor.fy")),
  ("fumi/keys", include_str!("../lisp/fumi/keys.fy")),
  ("fumi/modes", include_str!("../lisp/fumi/modes.fy")),
  ("fumi/move", include_str!("../lisp/fumi/move.fy")),
  ("fumi/prompt", include_str!("../lisp/fumi/prompt.fy")),
  ("fumi/search", include_str!("../lisp/fumi/search.fy")),
  ("fumi/shell", include_str!("../lisp/fumi/shell.fy")),
  ("fumi/theme", include_str!("../lisp/fumi/theme.fy")),
  ("fumi/view", include_str!("../lisp/fumi/view.fy")),
  ("fumi/windows", include_str!("../lisp/fumi/windows.fy")),
];

pub(crate) struct Session {
  is_finished: Rc<Cell<bool>>,
  output: Output,
  screen: Rc<RefCell<Screen>>,
  vm: Vm,
}

impl Session {
  pub(crate) fn attach(&mut self, path: &Utf8Path) -> Result {
    fy::live::attach(&mut self.vm, path)?;

    Ok(())
  }

  fn call(&mut self, name: &str, arguments: &[Option<&str>]) {
    let result = self.vm.scope(|scope| {
      let function = scope.global(name)?;

      let arguments = arguments
        .iter()
        .map(|argument| scope.value(argument.map(str::to_owned)))
        .collect::<fy::Result<Vec<Handle>>>()?;

      scope.call(function, &arguments).map(|_| ())
    });

    self.report(result);
  }

  pub(crate) fn draw(&mut self, width: usize, height: usize) -> Screen {
    self.screen.replace(Screen::new(width, height));

    let result = self.vm.scope(|scope| {
      let draw = scope.global("draw")?;

      let arguments = [scope.value(width)?, scope.value(height)?];

      scope.call(draw, &arguments).map(|_| ())
    });

    if let Err(error) = result {
      let mut screen = self.screen.borrow_mut();

      screen.clip(Region::new(width, height));

      screen.put(
        (0, to_i64(height) - 1),
        0,
        &Self::message(&error),
        Style::default(),
      );
    }

    self.screen.borrow().clone()
  }

  pub(crate) fn is_finished(&self) -> bool {
    self.is_finished.get()
  }

  pub(crate) fn is_waiting(&mut self) -> bool {
    self
      .vm
      .scope(|scope| {
        let waiting = scope.global("waiting?")?;

        let is_waiting = scope.call(waiting, &[])?;

        scope.extract::<bool>(is_waiting)
      })
      .unwrap_or_default()
  }

  pub(crate) fn key(&mut self, key: &Key) {
    self.call("on-key", &[Some(&key.name), key.text.as_deref()]);
  }

  fn load(&mut self, path: &Utf8Path) {
    let result = fs::read_to_string(path)
      .map_err(|error| {
        fy::Error::new(format!("`{path}` can't be read: {error}"))
      })
      .and_then(|source| {
        self
          .vm
          .scope(|scope| scope.run("init.fy", &source).map(|_| ()))
      });

    self.report(result);
  }

  fn message(error: &fy::Error) -> String {
    match error {
      fy::Error::Raised {
        diagnostic: Some(diagnostic),
        message,
        ..
      } if diagnostic.name.starts_with("fumi/") => message.clone(),
      error => error.to_string(),
    }
  }

  pub(crate) fn new(folder: Option<Utf8PathBuf>) -> Result<Self> {
    let mut vm = Vm::new();

    let output = Output::default();

    let is_finished = Rc::new(Cell::new(false));

    let screen = Rc::new(RefCell::new(Screen::default()));

    vm.output(output.clone());

    let scripts = SCRIPTS
      .iter()
      .map(|(name, source)| Package::new(name, source))
      .chain(library::all(Vec::new()))
      .chain([Buffers::default().package(), Self::screen_package(&screen)]);

    for package in scripts {
      vm.package(package);
    }

    let finished = is_finished.clone();

    vm.function("quit-now", move || finished.set(true))?;

    vm.raw_function("evaluate", |scope, arguments| {
      let [source] = fy::arguments(arguments)?;

      let source = scope.extract::<String>(source)?;

      scope.run("eval", &source)
    })?;

    if let Some(folder) = folder.clone() {
      vm.loader(move |module| {
        let name = format!("{module}.fy");

        let path = [folder.join(&name), folder.join(".fy").join(&name)]
          .into_iter()
          .find(|path| path.exists())
          .ok_or_else(|| fy::Error::undefined_module(module))?;

        fs::read_to_string(path)
          .map_err(|error| fy::Error::unreadable_module(module, error))
      });
    }

    vm.scope(|scope| {
      scope
        .run("fumi/main.fy", include_str!("../lisp/main.fy"))
        .map(|_| ())
    })?;

    let mut session = Self {
      is_finished,
      output,
      screen,
      vm,
    };

    if let Some(path) = folder.map(|folder| folder.join("init.fy"))
      && path.exists()
    {
      session.load(&path);
    }

    Ok(session)
  }

  pub(crate) fn open(&mut self, paths: &[Utf8PathBuf]) {
    for path in paths {
      self.call("open", &[Some(path.as_str())]);
    }
  }

  pub(crate) fn paste(&mut self, text: &str) {
    self.call("on-paste", &[Some(text)]);
  }

  fn report(&mut self, result: fy::Result) {
    let message = match result {
      Err(error) => Some(Self::message(&error)),
      Ok(()) => self.output.take(),
    };

    if let Some(message) = message {
      let _ = self.vm.scope(|scope| {
        let say = scope.global("report")?;

        let message = scope.value(message)?;

        scope.call(say, &[message]).map(|_| ())
      });
    }
  }

  fn screen_package(screen: &Rc<RefCell<Screen>>) -> Package {
    let [clip, cursor, put] = [(); 3].map(|()| screen.clone());

    Package::new("fumi/screen", include_str!("../lisp/fumi/screen.fy"))
      .function(
        "clip-screen",
        move |x: i64, y: i64, width: i64, height: i64| {
          clip.borrow_mut().clip(Region {
            height,
            width,
            x,
            y,
          });
        },
      )
      .function("place-cursor", move |x: i64, y: i64| {
        cursor.borrow_mut().place_cursor(x, y);
      })
      .raw_function("put-text", move |scope, arguments| {
        let [x, y, origin, text, style] = fy::arguments(arguments)?;

        let position = (scope.extract::<i64>(x)?, scope.extract::<i64>(y)?);

        let origin = scope.extract::<i64>(origin)?;

        let text = scope.extract::<String>(text)?;

        let style = scope
          .extract::<String>(style)?
          .parse::<Style>()
          .map_err(fy::Error::new)?;

        let end = put.borrow_mut().put(position, origin, &text, style);

        scope.value(end)
      })
      .function("text-width", |text: String| functions::width(&text))
  }

  pub(crate) fn tick(&mut self) {
    self.vm.poll();

    if self.is_waiting() {
      self.call("on-tick", &[]);
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    fy::live::{self, Client, Request},
    indoc::indoc,
    pretty_assertions::assert_eq,
    tempfile::TempDir,
  };

  struct Test {
    _tempdir: TempDir,
    folder: Utf8PathBuf,
    session: Session,
  }

  impl Test {
    #[track_caller]
    fn file(self, name: &str, expected: &str) -> Self {
      assert_eq!(
        fs::read_to_string(self.folder.join(name)).unwrap(),
        expected
      );

      self
    }

    fn keys(mut self, keys: &str) -> Self {
      for name in keys.split(' ') {
        self.session.key(&Key {
          name: name.into(),
          text: None,
        });
      }

      self
    }

    fn new(files: &[(&str, &str)]) -> Self {
      let tempdir = TempDir::new().unwrap();

      let folder =
        Utf8PathBuf::from_path_buf(tempdir.path().to_owned()).unwrap();

      for (name, contents) in files {
        let path = folder.join(name);

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
      }

      Self {
        session: Session::new(Some(folder.clone())).unwrap(),
        _tempdir: tempdir,
        folder,
      }
    }

    fn open(mut self, name: &str) -> Self {
      self.session.open(&[self.folder.join(name)]);

      self
    }

    #[track_caller]
    fn screen(mut self, expected: &str) -> Self {
      let screen = self.session.draw(40, 6).to_string();

      assert_eq!(
        screen
          .replace(self.folder.as_str(), "")
          .lines()
          .map(|line| format!("|{line}\n"))
          .collect::<Vec<String>>()
          .concat(),
        expected
      );

      self
    }

    fn text(mut self, text: &str) -> Self {
      for character in text.chars() {
        self.session.key(&Key {
          name: if character == ' ' {
            "space".into()
          } else {
            character.into()
          },
          text: Some(character.into()),
        });
      }

      self
    }

    fn wait(mut self) -> Self {
      while self.session.is_waiting() {
        self.session.tick();
      }

      self
    }
  }

  #[test]
  fn attaching() {
    let mut test = Test::new(&[]);

    let path = test.folder.join("foo");

    test.session.attach(&path).unwrap();

    let client = Client::connect(&path).unwrap();

    client
      .requests
      .send(Request::Evaluate {
        call: None,
        name: "foo".into(),
        source: "(edit.insert \"bar\")".into(),
      })
      .unwrap();

    while !matches!(client.events.try_recv(), Ok(live::Event::Done { .. })) {
      test.session.tick();
    }

    test.screen(indoc! {"
      | 1 bar
      |
      |
      |
      | scratch +                    text  1:4
      |
    "});
  }

  #[test]
  fn commands_by_name() {
    Test::new(&[])
      .text("foo")
      .keys("alt-x")
      .text("line-s")
      .keys("tab enter")
      .text("x")
      .keys("alt-x")
      .text("foo")
      .keys("enter")
      .screen(indoc! {"
        | 1 xfoo
        |
        |
        |
        | scratch +                    text  1:2
        |there is no command `foo`
      "});
  }

  #[test]
  fn configuration() {
    Test::new(&[
      (
        "init.fy",
        indoc! {r#"
          (import shout)

          (bind "ctrl-t" shout.shout)
          (add-mode
            (Mode "foo"
              extensions: ["foo"]
              keys: (with-key {} "enter" (fn () (edit.insert "bar")))))
        "#},
      ),
      (
        "shout.fy",
        indoc! {r#"
          (import fumi/edit)
          (export shout)
          (define (shout) (edit.insert "HEY"))
        "#},
      ),
    ])
    .open("x.foo")
    .keys("ctrl-t enter")
    .screen(indoc! {"
      | 1 HEYbar
      |
      |
      |
      | x.foo +                       foo  1:7
      |
    "});
  }

  #[test]
  fn configuration_errors() {
    Test::new(&[("init.fy", "(define foo 1)\n(foo.bar)")])
      .screen(indoc! {"
        | 1
        |
        |
        |
        | scratch                      text  1:1
        |init.fy:2:1: integer has no field `bar`
      "})
      .text("x")
      .screen(indoc! {"
        | 1 x
        |
        |
        |
        | scratch +                    text  1:2
        |
      "});
  }

  #[test]
  fn editing() {
    #[track_caller]
    fn case(text: &str, keys: &str, expected: &str) {
      Test::new(&[("foo", text)])
        .open("foo")
        .keys(keys)
        .keys("ctrl-x ctrl-s")
        .file("foo", expected);
    }

    case("foo", "right backspace", "oo");
    case("foo", "right delete", "fo");
    case("foo bar", "alt-d", " bar");
    case("foo\n\nbar", "alt-f alt-f alt-backspace", "foo\n\n");
    case("foo\nbar", "ctrl-k", "\nbar");
    case("foo\nbar", "ctrl-k ctrl-k ctrl-e ctrl-y", "bar\n");
    case(
      "foo bar",
      "ctrl-space alt-f ctrl-w ctrl-e ctrl-y",
      " barfoo",
    );
    case("foo", "ctrl-space ctrl-e alt-w ctrl-y", "foofoo");
    case("foo", "ctrl-x h backspace", "");
    case("  foo", "ctrl-e enter tab", "  foo\n    ");
    case("foo", "ctrl-k ctrl-/", "foo");
    case("foo", "ctrl-k ctrl-/ alt-/", "");
    case("foo", "ctrl-w", "foo");
  }

  #[test]
  fn highlighting() {
    let mut test =
      Test::new(&[("foo.rs", "let foo = \"let\"; // let")]).open("foo.rs");

    let style = |style: &str| style.parse::<Style>().unwrap();

    let mut expected = Screen::new(40, 6);

    let [plain, reverse] = ["", "reverse"].map(style);

    expected.put((0, 0), 0, " 1 ", style("bright-black"));

    let mut x = 3;

    for (text, style) in [
      ("let", style("magenta")),
      (" foo = ", plain),
      ("\"let\"", style("green")),
      ("; ", plain),
      ("// let", style("bright-black")),
    ] {
      x = expected.put((x, 0), 3, text, style);
    }

    expected.put(
      (0, 4),
      0,
      " foo.rs                       rust  1:1 ",
      reverse,
    );

    expected.place_cursor(3, 0);

    assert_eq!(test.session.draw(40, 6), expected);
  }

  #[test]
  fn moving() {
    #[track_caller]
    fn case(contents: &str, keys: &str, expected: &str) {
      let mut test = Test::new(&[("foo", contents)]).open("foo").keys(keys);

      let screen = test.session.draw(40, 6).to_string();

      let status = screen.lines().nth(4).unwrap();

      assert_eq!(status.split_whitespace().last(), Some(expected));
    }

    case("foo", "left", "1:1");
    case("foo", "ctrl-e right", "1:4");
    case("foo\nbar", "ctrl-e right", "2:1");
    case("foo\n\nbar", "ctrl-e down down", "3:4");
    case("foo\n\nbar", "ctrl-e down left", "1:4");
    case("foo bar", "alt-f alt-f alt-b", "1:5");
    case("foo\nbar", "alt-> alt-< down", "2:1");
    case(&"\n".repeat(50), "page-down page-down page-up", "21:1");
  }

  #[test]
  fn opening() {
    let test = Test::new(&[("foo", "foo"), ("bar", "bar")]);

    let path = test.folder.join("ba").as_str().to_owned();

    let mut test = test
      .open("foo")
      .keys("ctrl-x ctrl-f ctrl-u")
      .text(&path)
      .keys("tab enter ctrl-x b tab enter")
      .screen(indoc! {"
        | 1 foo
        |
        |
        |
        | foo                          text  1:1
        |
      "})
      .keys("ctrl-x k")
      .screen(indoc! {"
        | 1 bar
        |
        |
        |
        | bar                          text  1:1
        |
      "})
      .open("");

    let screen = test.session.draw(200, 1).to_string();

    assert_eq!(screen, format!("`{}` is a folder\n", test.folder.join("")));
  }

  #[test]
  fn packages() {
    Test::new(&[
      ("init.fy", "(import foo/bar)"),
      (
        ".fy/foo/bar.fy",
        "(import fumi/edit) (export) (edit.insert \"baz\")",
      ),
    ])
    .screen(indoc! {"
      | 1 baz
      |
      |
      |
      | scratch +                    text  1:4
      |
    "});
  }

  #[test]
  fn quitting() {
    let test = Test::new(&[]).keys("ctrl-x ctrl-c");

    assert!(test.session.is_finished());

    let test = Test::new(&[])
      .text("foo")
      .keys("ctrl-x ctrl-c")
      .screen(indoc! {"
        | 1 foo
        |
        |
        |
        | scratch +                    text  1:4
        |quit without saving scratch? (y/n)
      "})
      .text("n")
      .keys("enter");

    assert!(!test.session.is_finished());

    let test = test.keys("ctrl-x ctrl-c").text("y").keys("enter");

    assert!(test.session.is_finished());
  }

  #[test]
  fn readme() {
    let readme = include_str!("../README.md").replace("\r\n", "\n");

    let scripts = readme
      .split("```fy\n")
      .skip(1)
      .map(|block| block.split_once("```\n").unwrap().0)
      .collect::<Vec<&str>>();

    Test::new(&[("init.fy", &scripts.concat())])
      .open("foo.toml")
      .screen(indoc! {"
        | 1
        |
        |
        |
        | foo.toml                     toml  1:1
        |
      "})
      .keys("ctrl-t tab")
      .screen(indoc! {"
        | 1 hello
        |
        |
        |
        | foo.toml +                  toml  1:10
        |
      "});
  }

  #[test]
  fn running_code() {
    Test::new(&[])
      .keys("alt-:")
      .text("(define (foo) (edit.insert \"bar\"))")
      .keys("enter alt-:")
      .text("(bind \"f1\" foo)")
      .keys("enter f1 alt-:")
      .text("(+ 1 2)")
      .keys("enter")
      .screen(indoc! {"
        | 1 bar
        |
        |
        |
        | scratch +                    text  1:4
        |3
      "});
  }

  #[test]
  fn scrolling() {
    Test::new(&[(
      "foo",
      &(1..=12)
        .map(|i| format!("{i}\n"))
        .collect::<Vec<String>>()
        .concat(),
    )])
    .open("foo")
    .keys("alt->")
    .screen(indoc! {"
      | 10 10
      | 11 11
      | 12 12
      | 13
      | foo                         text  13:1
      |
    "})
    .text(&"y".repeat(40))
    .screen(indoc! {"
      | 10
      | 11
      | 12
      | 13 yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
      | foo +                      text  13:41
      |
    "});
  }

  #[test]
  fn searching() {
    Test::new(&[("foo", "foo bar\nbar\n")])
      .open("foo")
      .keys("ctrl-s")
      .text("bar")
      .keys("ctrl-s enter")
      .text("x")
      .screen(indoc! {"
        | 1 foo bar
        | 2 barx
        | 3
        |
        | foo +                        text  2:5
        |
      "})
      .keys("ctrl-r")
      .text("foo")
      .keys("ctrl-g ctrl-s")
      .text("baz")
      .screen(indoc! {"
        | 1 foo bar
        | 2 barx
        | 3
        |
        | foo +                        text  1:7
        |search: baz
      "});
  }

  #[test]
  fn shell() {
    Test::new(&[])
      .text("foo")
      .keys("alt-!")
      .text("echo bar")
      .keys("enter")
      .wait()
      .text("x")
      .screen(indoc! {"
        | 1 foox
        |
        | scratch +                    text  1:5
        | 4
        | *echo bar*                   text  4:1
        |
      "})
      .keys("alt-!")
      .text("echo bar")
      .keys("enter")
      .wait()
      .keys("ctrl-x o ctrl-x 1")
      .screen(indoc! {"
        | 1 $ echo bar
        | 2 bar
        | 3 [ended with 0]
        | 4
        | *echo bar*                   text  4:1
        |
      "})
      .keys("ctrl-c")
      .screen(indoc! {"
        | 1 $ echo bar
        | 2 bar
        | 3 [ended with 0]
        | 4
        | *echo bar*                   text  4:1
        |nothing is running
      "});
  }

  #[cfg(unix)]
  #[test]
  fn shell_pipe() {
    Test::new(&[("foo", "b\na\n")])
      .open("foo")
      .keys("alt-|")
      .text("sort")
      .keys("enter")
      .screen(indoc! {"
        | 1 a
        | 2 b
        | 3
        |
        | foo +                        text  3:1
        |
      "})
      .keys("alt-|")
      .text("echo bar >&2; false")
      .keys("enter")
      .screen(indoc! {"
        | 1 a
        | 2 b
        | 3
        |
        | foo +                        text  3:1
        |`echo bar >&2; false` failed: bar
      "});
  }

  #[cfg(unix)]
  #[test]
  fn shell_stop() {
    Test::new(&[])
      .keys("alt-!")
      .text("sleep 60; :")
      .keys("enter ctrl-c")
      .wait()
      .screen(indoc! {"
        | 1
        |
        | scratch                      text  1:1
        | 3
        | *sleep 60; :*                text  3:1
        |`sleep 60; :` stopped
      "})
      .keys("alt-!")
      .text("sleep 60; :")
      .keys("enter ctrl-x o ctrl-x k")
      .wait()
      .screen(indoc! {"
        | 1
        |
        | scratch                      text  1:1
        | 1
        | scratch                      text  1:1
        |
      "});
  }

  #[test]
  fn starts_empty() {
    Test::new(&[])
      .keys("ctrl-x")
      .screen(indoc! {"
      | 1
      |
      |
      |
      | scratch                      text  1:1
      |ctrl-x
    "})
      .keys("z")
      .screen(indoc! {"
      | 1
      |
      |
      |
      | scratch                      text  1:1
      |`ctrl-x z` does nothing
    "});
  }

  #[test]
  fn typing() {
    let mut test = Test::new(&[]).text("foo bar").keys("enter");

    test.session.paste("a\r\nb");

    test.keys("ctrl-/ ctrl-/ ctrl-/").screen(indoc! {"
      | 1 foo
      |
      |
      |
      | scratch +                    text  1:4
      |
    "});
  }

  #[test]
  fn windows() {
    let test = Test::new(&[("foo", "foo\nbar\nbaz"), ("bar", "bar")]);

    test
      .open("bar")
      .open("foo")
      .keys("down ctrl-x 2 up enter ctrl-x o")
      .text("x")
      .screen(indoc! {"
        | 1
        | 2 foo
        | foo +                        text  2:1
        | 3 xbar
        | foo +                        text  3:2
        |
      "})
      .keys("ctrl-x 3 ctrl-x b tab enter")
      .screen(indoc! {"
        | 1
        | 2 foo
        | foo +                        text  2:1
        | 1 bar             │ 3 xbar
        | bar     text  1:1 │ foo +    text  3:2
        |
      "})
      .keys("ctrl-x k")
      .screen(indoc! {"
        | 1
        | 2 foo
        | foo +                        text  2:1
        | 3 xbar            │ 3 xbar
        | foo +   text  3:2 │ foo +    text  3:2
        |
      "})
      .keys("ctrl-x 0")
      .screen(indoc! {"
        | 1
        | 2 foo
        | foo +                        text  2:1
        | 3 xbar
        | foo +                        text  3:2
        |
      "})
      .keys("ctrl-x 1 ctrl-x 0")
      .screen(indoc! {"
        | 3 xbar
        | 4 baz
        |
        |
        | foo +                        text  3:2
        |this is the only window
      "});
  }

  #[test]
  fn windows_on_a_closed_file() {
    Test::new(&[("foo", "foo")])
      .open("foo")
      .keys("ctrl-x 3 ctrl-x k ctrl-x o")
      .screen(indoc! {"
        | 1                 │ 1
        |                   │
        |                   │
        |                   │
        | scratch text  1:1 │ scratch  text  1:1
        |
      "});
  }

  #[test]
  fn same_name_in_two_folders() {
    let test = Test::new(&[("foo", "foo")]);

    fs::create_dir(test.folder.join("bar")).unwrap();
    fs::write(test.folder.join("bar/foo"), "bar").unwrap();

    test
      .open("foo")
      .open("bar/foo")
      .open("foo")
      .keys("ctrl-x b tab enter")
      .screen(indoc! {"
        | 1 bar
        |
        |
        |
        | foo                          text  1:1
        |
      "});
  }
}
