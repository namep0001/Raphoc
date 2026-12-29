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

Run a verified IR program using the interpreter:

```sh
cargo run -p raphoc-compiler -- run examples/hello-fa.raphoc
```

Persian alias: `اجرا`. The interpreter supports scalar values, arithmetic and comparisons, function calls with unambiguous targets, branches, loops, arrays, array mutation, class constructors, field initialization, instance methods and the built-in `چاپ` / `print` output functions. It enforces a one-million-step execution budget and a maximum call depth of 256.

String and character literals support common escapes and Unicode scalar escapes such as `\\u{1F600}`. The interpreter is an execution path for the current IR subset. It is not native code generation, and it does not yet support indirect calls, generic overload binding, virtual dispatch across inheritance, custom property accessor bodies and static class state, external libraries or package imports. Programs that depend on those features must not be treated as supported runtime workloads.

Benchmark repeated execution of an already compiled IR module:

```sh
cargo run --release -p raphoc-compiler -- bench examples/run-en.raphoc 1000
```

The benchmark performs 10 warm-up runs followed by 5 measured samples and reports minimum, median and maximum nanoseconds per interpreter invocation. Lexing, parsing, type checking and IR lowering are excluded; VM initialization and execution are included. Results are meaningful only when recorded with the Rust version, machine, build profile and exact source revision.

Print the validated control-flow intermediate representation:

```sh
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
```

Persian alias:

```sh
cargo run -p raphoc-compiler -- میانی examples/hello-fa.raphoc
```

Run the optimizer and print the optimized IR:

```sh
cargo run -p raphoc-compiler -- opt examples/hello-fa.raphoc
```

Persian alias: `بهینه`. The optimizer folds supported constant expressions, propagates immutable temporary constants across basic blocks, simplifies branches with known Boolean conditions, and removes blocks made unreachable by those simplifications.

Convert Persian keywords to their internal English spellings for compiler debugging:

```sh
cargo run -p raphoc-compiler -- normalize examples/hello-fa.raphoc
```

## Persian command aliases

Persian source projects may use fully Persian command names:

```sh
raphoc واژه‌ها examples/hello-fa.raphoc
raphoc درخت examples/hello-fa.raphoc
raphoc بررسی examples/hello-fa.raphoc
raphoc میانی examples/hello-fa.raphoc
raphoc بهینه examples/hello-fa.raphoc
raphoc همسان‌سازی examples/hello-fa.raphoc
```

The aliases run the same compiler stages as their English counterparts.

## Current commands

| Command | Current behavior |
|---|---|
| `normalize` | Development-only Persian keyword normalization |
| `tokens` | Print tokens and source positions |
| `parse` | Print the initial syntax tree |
| `check` | Run lexer, parser, delimiter, semantic and initial type checks |
| `run` | Validate, lower, verify and execute a supported IR program |
| `bench` | Measure repeated execution of a supported IR program |
| `ir` | Validate a source file and print its control-flow IR |
| `opt` | Validate, propagate and fold constants, simplify constant branches, remove unreachable blocks, verify again, and print optimized IR |

## Not available yet

The compiler does not yet support `build`, `run`, `test`, package installation or native executable generation. These commands will be added only when their implementations are ready.
