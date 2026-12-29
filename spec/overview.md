# Raphoc language overview

## Purpose

Raphoc is a general-purpose, statically typed language with a familiar component-oriented, brace-delimited programming style. It aims to combine native compilation and predictable memory behavior with a broad package ecosystem and approachable tooling.

## Language independence

Raphoc defines its own grammar, semantics, type system, runtime contract, standard library and tooling. Rust is currently used to implement the compiler; it is not the language Raphoc is designed to imitate or depend on. Do not inherit Rust syntax or semantics accidentally. Any adopted design must be an explicit, documented Raphoc language decision.

The first complete compiler may be implemented in Rust as a bootstrap compiler. After the Raphoc language and standard library are sufficiently complete, the compiler must be reimplemented in Raphoc and must compile and rebuild itself. The self-hosted compiler must eventually be buildable and distributable without requiring the Rust compiler. See [the self-hosting plan](../architecture/compiler-self-hosting.md).

## Three authoring modes

### English text

English is a canonical source spelling. It uses familiar keywords such as `using`, `public`, `class`, `void`, `if` and `return`.

### Persian text

Persian is a canonical source spelling, not a translation layer exposed only in examples. Persian keywords, built-in names, diagnostics, documentation and editor commands are part of the design. Persian source is UTF-8 and must be displayed with bidirectional-text-aware editor behavior.

### Visual graphs

A visual program is a graph of typed nodes. Graphs lower into the same language-neutral intermediate representation as text programs. The graph format must preserve source metadata and support deterministic serialization.

## Syntax direction

The language adopts the coding feel of Unity C#: classes, fields, methods, braces, explicit access modifiers, component-style lifecycle methods when using the optional engine library, and concise method calls. It does not inherit Unity's runtime or require Unity.

## Compilation direction

The intended pipeline is:

1. UTF-8 source decoding and Unicode-aware lexing.
2. Parsing into a language-neutral syntax tree.
3. Name resolution and static type checking.
4. Ownership and borrowing analysis.
5. Lowering into an intermediate representation.
6. Optimization and native code generation through LLVM.
7. Linking with selected runtime services.

The compiler may use LLVM, but the language specification must not depend on LLVM-specific behavior.

## Memory model direction

The current design target is hybrid:

- Value types and ownership-oriented resources use deterministic lifetime rules.
- Reference-counted shared ownership may be available for selected high-level objects. A tracing collector is not part of the default runtime.
- Interoperability boundaries make allocation, ownership transfer and cleanup explicit.
- No garbage collector or runtime service may be silently required by a supposedly standalone native program.

The exact ownership rules remain unspecified until the type-system milestone. This document does not claim that Raphoc is currently memory-safe.

## Python interoperability

Python support is planned as an explicit bridge, likely based on embedding or linking CPython. It will permit selected Python modules to be called without pretending Python code itself becomes native machine code. Python execution, GIL behavior, object lifetime and packaging costs must be documented.

## Non-goals

- Requiring Unity.
- Claiming every Python package can be used without adaptation.
- Claiming visual graphs can represent every possible low-level text construct.
- Promising Rust-equivalent performance before benchmark evidence exists.
