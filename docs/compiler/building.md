# Building the compiler

## Current status

The Rust compiler crate is an early front-end foundation. It currently provides a source normalizer for the initial Persian keyword table and a basic delimiter check. It does **not** yet parse the complete language, type-check programs, enforce ownership, generate LLVM IR or emit executables.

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

Check balanced delimiters:

```sh
cargo run -p raphoc-compiler -- check examples/hello-fa.raphoc
```

The normalizer is a development aid, not a production compiler. It preserves string and comment contents and reports malformed delimiter structure. Its output is intended for compiler development and should not be used as a source-to-source formatter.
