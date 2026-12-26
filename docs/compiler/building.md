# Building the compiler

## Current status

The Rust compiler crate now contains an early Unicode-aware bilingual lexer and a parser for a deliberately small language subset: imports, classes, fields, methods, parameters, blocks, return statements, conditionals, loops, local variables and basic expressions. It does **not** yet type-check programs, enforce ownership, generate LLVM IR or emit executables.

## Requirements

- Rust stable toolchain (edition 2021).
- Cargo.

## Build

From the repository root:

```sh
cargo build --workspace
```

## Run

Normalize Persian keywords into their internal English spellings:

```sh
cargo run -p raphoc-compiler -- normalize examples/hello-fa.raphoc
```

Print the token stream with source positions:\n\n```sh\ncargo run -p raphoc-compiler -- tokens examples/hello-fa.raphoc\n```\n\nPrint the parsed syntax tree:\n\n```sh\ncargo run -p raphoc-compiler -- parse examples/hello-fa.raphoc\n```\n\nValidate lexical structure, delimiters and the implemented grammar subset:

```sh
cargo run -p raphoc-compiler -- check examples/hello-fa.raphoc
```

The normalizer is a development aid, not a production compiler. The lexer recognizes English and Persian keywords as the same token kinds, preserves original source spellings, skips comments, handles quoted literals and accepts Persian, Arabic-Indic and ASCII digits. The parser builds an initial syntax tree. Grammar coverage is incomplete; successful validation does not imply type correctness or executable output.
