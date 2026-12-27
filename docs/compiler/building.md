# Building the compiler

## Current status

The Rust compiler crate contains an early Unicode-aware bilingual lexer and parser for a deliberately limited language subset. It supports imports, classes, structs, interfaces, top-level functions, fields, auto-properties, constructors, methods, parameters, blocks, local variables, return statements, conditionals, while/for loops, loop controls, arrays, indexing, object creation and basic expressions.

The compiler performs structural semantic checks, primitive and class-aware type checks, definite-assignment checks, inheritance-aware member lookup, and overload resolution for functions, methods and constructors.

An initial control-flow IR lowers functions, methods and constructors into numbered basic blocks. Its verifier checks block structure, value definitions and uses, dominance, return-value presence, unique parameter names, and a limited set of operand types when operands are direct constants. It validates Boolean branch conditions, numeric arithmetic/comparison operands, Boolean logical operands, and supported unary operators. It cannot infer types for values from loads, calls, fields, arrays, or object construction; this is not yet a complete typed IR. The optimizer performs constant folding, cross-block propagation for immutable temporaries, constant-branch simplification and unreachable-block pruning. There is no execution backend or native executable output.

## Requirements

- Rust stable toolchain (edition 2021).
- Cargo.

## Build

```sh
cargo build --workspace
```

## Run

```sh
cargo run -p raphoc-compiler -- normalize examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- tokens examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- parse examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- check examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- opt examples/hello-fa.raphoc
```

The Persian aliases for IR and optimization are `میانی` and `بهینه`.

## Build limitations

Successful validation means that the source fits the implemented subset. It does not imply full language conformance, memory safety, native performance or executable output. See the [IR specification](../../spec/intermediate-representation.md) for the current lowering model and limitations.
