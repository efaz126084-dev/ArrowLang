# Getting Started

## Requirements

- Rust 1.85 or newer (the compiler itself is built with cargo).
- A C compiler on `PATH`: `gcc`, `cc`, or `clang`. Lightning never embeds a
  compiler path; it probes `CC`, then `gcc`, `cc`, and `clang` on `PATH`.

## Build the compiler

```sh
cargo build --release --bin arrow
```

The binary lands in `target/release/arrow` (`arrow.exe` on Windows).

## Run a program

```sh
arrow run examples/hello.arw
```

`arrow build` compiles without running. `arrow check` parses and checks
without emitting code.

## Project layout

`arrow init myapp` writes `arrow.toml` and a starter `src/main.arw`. Run it
from the project root:

```sh
arrow run .
```

The runtime headers (`src/arrow_*_runtime.h`) must stay next to the binary,
or set `ARROW_RUNTIME_DIR` to the directory that contains them.
