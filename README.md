# lwrap

Wrap fixed-width text without breaking words. lwrap reads a file or standard
input, reflows it to a column budget, and writes the result back out.

```
$ printf 'the quick brown fox jumps over the lazy dog\n' > notes.txt
$ lwrap notes.txt --width 24
the quick brown fox
jumps over the lazy
dog
```

## Quick start

```
cargo build --release
./target/release/lwrap notes.txt --width 72
```

Piping works the same way; `-` means standard input:

```
cat notes.txt | lwrap - --width 72
```

## How it works

Each input line is split on whitespace and emitted greedily: a word joins the
current line while it still fits, otherwise the line is flushed and the word
starts the next one. Leading spaces count as an indent and are subtracted from
the budget, so indented blocks keep their shape.

Nothing is hyphenated. A word wider than the budget lands on its own over-long
line unless `--break-long-words` is set, which cuts it into budget-sized
chunks. Widths are counted in characters, not bytes.

## Options

| flag | default | meaning |
| --- | --- | --- |
| `-w`, `--width N` | 72 | column budget for output lines |
| `--break-long-words` | off | split words wider than the budget |
| `-o`, `--output FILE` | stdout | write wrapped text to a file |
| `-h`, `--help` | | print usage |

Widths must be between 1 and 1000; anything else exits 2 with a message on
stderr.

## Project layout

```
src/lib.rs      crate root and re-exports
src/wrap.rs     wrapping engine and option validation
src/main.rs     argument parsing plus buffered IO
tests/          integration tests over the public API
```

## Development

```
git clone https://github.com/s0seductivex/lwrap
cd lwrap
cargo test
cargo clippy --all-targets
```

## Limitations

- No hyphenation or language-specific line breaking rules.
- Tabs are ordinary characters, not tab stops.
- Input is streamed line by line, so one very long line is held in memory
  before it gets wrapped.

MIT licensed, see `LICENSE`.
