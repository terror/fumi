set dotenv-load

export CARGO_TERM_COLOR := 'always'

alias f := fmt
alias t := test

default:
  just --list

[group: 'check']
ci: check clippy forbid fmt-check test

[group: 'check']
check:
  ./bin/check

[group: 'check']
clippy:
  cargo clippy --all-targets -- --deny warnings

[group: 'format']
fmt:
  cargo fmt
  fy fmt lisp

[group: 'format']
fmt-check:
  cargo fmt -- --check

[group: 'check']
forbid:
  ./bin/forbid

[group: 'dev']
run *args:
  cargo run --release -- {{ args }}

[group: 'test']
test:
  cargo test

[group: 'dev']
watch +command='test':
  cargo watch --clear --exec '{{ command }}'
