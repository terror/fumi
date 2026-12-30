## fumi

[![build](https://img.shields.io/github/actions/workflow/status/terror/fumi/ci.yaml?branch=master&style=flat&labelColor=1d1d1d&color=424242&logo=GitHub%20Actions&logoColor=white&label=build)](https://github.com/terror/fumi/actions/workflows/ci.yaml)

**fumi** is a text editor for the terminal, written in a lisp you can change
while it runs.

> [!WARNING]
> **fumi is early pre-alpha and will change a lot. Keep a copy of what you edit.**

It works like Emacs. A small core in Rust holds the text and draws the screen.
Everything else is written in [fy](https://github.com/terror/fy), a lisp that
lives inside Rust programs: every key, every command, the prompts, the search,
the colors and even the status line. The scripts are in [`lisp`](lisp).

## Installation

```bash
cargo install --git https://github.com/terror/fumi
```

## Usage

`fumi foo.rs bar.md` opens files. `ctrl-x ctrl-c` quits.

| | |
| --- | --- |
| `ctrl-x ctrl-f`, `ctrl-x ctrl-s`, `ctrl-x ctrl-w` | open, save, save as |
| `ctrl-x b`, `ctrl-x k` | switch to another file, close this one |
| `ctrl-x 2`, `ctrl-x 3`, `ctrl-x o` | split below, split to the right, go to the next window |
| `ctrl-x 0`, `ctrl-x 1` | close this window, close all the others |
| `ctrl-a`, `ctrl-e`, `alt-b`, `alt-f`, `alt-<`, `alt->` | move by line, by word, to either end |
| `ctrl-space`, `ctrl-w`, `alt-w`, `ctrl-y` | select, cut, copy, paste |
| `ctrl-k` | cut the rest of the line |
| `ctrl-/`, `alt-/` | undo, redo |
| `ctrl-s`, `ctrl-r` | search forward, search back |
| `alt-x` | run a command by name, with `tab` to complete it |
| `alt-!`, `ctrl-c` | run a shell command, stop it |
| `alt-\|` | put what is selected, or everything, through a shell command |
| `alt-:` | run some code |
| `ctrl-g` | never mind |

A shell command runs in the folder of the file you are looking at. Its output
shows up in another window while you go on writing. `alt-|` waits for the
command, so use it for quick ones such as `sort`.

## Changing it

Press `alt-:` and type an expression. It runs inside the editor:

```fy
(bind "ctrl-t" (fn () (edit.insert "hello")))
```

Now `ctrl-t` writes "hello". To keep it, put it in `~/.config/fumi/init.fy`,
which runs when the editor starts:

```fy
(import fy/time)

(define (insert-date)
  (edit.insert (slice (time.format (time.now)) 0 10)))

(add-commands {insert-date:})
(bind "ctrl-x d" insert-date)

(set-style "comment" "italic #7a8478")

(add-mode
  (Mode "toml"
    extensions: ["toml"]
    rules: [["#.*" "comment"]
            [r"^\[.*\]" "heading"]
            [r"^[\w-]+" "type"]]
    keys: (with-key {} "tab" (fn () (edit.insert "    ")))))
```

[fumi-modes](https://github.com/terror/fumi-modes) has this one and others, such
as Python, Go and shell. `fy add` puts a
[package](https://github.com/terror/fy/blob/master/docs/language/packages.md) like
it in your folder. The command comes from `cargo install fy-cli`:

```bash
cd ~/.config/fumi
fy add https://github.com/terror/fumi-modes
```

Then `(import fumi-modes)` in `init.fy` turns it on.

A mode says how one kind of file looks, and which keys work differently in it.
Other files in that folder can be imported, so `(import work)` loads
`~/.config/fumi/work.fy`. A mistake shows up on the last line and never stops
the editor.

## Changing it from outside

```bash
fumi --live fumi.live foo.rs
```

While that runs, `fy attach fumi.live` in another terminal gives you a prompt
inside the editor, and what you run there shows up on the screen. If a script
fails while you are attached, the editor waits: look around, define the function
again, and `:retry` carries on. The
[guide](https://github.com/terror/fy/blob/master/docs/embedding/live.md) has the
rest. The `fy` command comes from `cargo install fy-cli`.
