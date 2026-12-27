# Building the compiler

## Current status

The Rust compiler crate now contains an early Unicode-aware bilingual lexer and a parser for a deliberately small language subset: imports, classes, structs, interfaces, top-level functions, fields, auto-properties, constructors, methods, parameters, blocks, return statements, conditionals, while/for loops, loop controls, local variables, array literals, indexing, object creation and basic expressions. It also runs early semantic checks for duplicate declarations, duplicate parameters, basic return rules and loop-control placement. It now performs an initial static type pass for primitive expressions, assignments, conditions, arrays and known class members. It includes overload resolution for functions, methods and constructors, plus an initial control-flow IR lowering pass. The IR is not LLVM IR and is not executable. The compiler does **not** yet provide complete type inference, generic checking, ownership analysis, a native backend or executable output.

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

Print the validated intermediate representation:

```sh
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
```

The normalizer is a development aid, not a production compiler. The lexer recognizes English and Persian keywords as the same token kinds, preserves original source spellings, skips comments, handles quoted literals and accepts Persian, Arabic-Indic and ASCII digits. The parser builds an initial syntax tree and the semantic pass checks a limited set of structural and primitive type rules. Grammar coverage is incomplete; successful validation does not imply full type correctness or executable output.
