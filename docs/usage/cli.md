# Compiler command-line usage

## Build the compiler prototype

```sh
cargo build --workspace
```

## Inspect source

Print the bilingual token stream:

```sh
cargo run -p raphoc-compiler -- tokens examples/hello-fa.raphoc
```

Print the syntax tree:

```sh
cargo run -p raphoc-compiler -- parse examples/hello-fa.raphoc
```

Validate lexical structure, delimiters, the implemented grammar subset, structural semantic rules and initial static type checks:

```sh
cargo run -p raphoc-compiler -- check examples/hello-fa.raphoc
```

Convert Persian keywords to their internal English spellings for compiler debugging:

```sh
cargo run -p raphoc-compiler -- normalize examples/hello-fa.raphoc
```

## Current commands

| Command | Current behavior |
|---|---|
| `normalize` | Development-only Persian keyword normalization |
| `tokens` | Print tokens and source positions |
| `parse` | Print the initial syntax tree |
| `check` | Run lexer, parser, delimiter and limited semantic checks |

## Not available yet

The compiler does not yet support `build`, `run`, `test`, package installation or native executable generation. These commands will be added only when their implementations are ready.
