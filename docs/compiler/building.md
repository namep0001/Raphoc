# Building the compiler

## Current status

The Rust compiler crate contains an early Unicode-aware bilingual lexer and parser for a deliberately limited language subset. It supports imports, classes, structs, interfaces, top-level functions, fields, auto-properties, constructors, methods, parameters, blocks, local variables, return statements, conditionals, while/for loops, loop controls, arrays, indexing, object creation and basic expressions.

The compiler performs structural semantic checks, primitive and class-aware type checks, definite-assignment checks, inheritance-aware member lookup, and overload resolution for functions, methods and constructors.

An initial control-flow intermediate representation (IR) lowers functions, methods and constructors into numbered basic blocks with explicit branches and jumps. The structural verifier checks block IDs and targets, required terminators, unique temporary-value definitions, use-before-definition, cross-block dominance, function return-value presence contracts, and unique parameter names. A conservative block-local constant-folding pass is available through the `opt` / `بهینه` CLI command. It also prunes control-flow blocks made unreachable by constant-branch simplification. The IR is not typed SSA and cannot execute code. There is no native backend or executable output yet.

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

Print the token stream with source positions:

```sh
cargo run -p raphoc-compiler -- tokens examples/hello-fa.raphoc
```

Print the parsed syntax tree:

```sh
cargo run -p raphoc-compiler -- parse examples/hello-fa.raphoc
```

Validate lexical structure, delimiters, semantic rules and the implemented type-system subset:

```sh
cargo run -p raphoc-compiler -- check examples/hello-fa.raphoc
```

Print the validated control-flow IR:

```sh
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
```

The Persian alias is `میانی`.

## Build limitations

Successful validation means that the source fits the implemented subset. It does not imply full language conformance, memory safety, native performance or executable output. See the [IR specification](../../spec/intermediate-representation.md) for the current lowering model and its limitations.
