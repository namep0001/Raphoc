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
| `ir` | Validate a source file and print its control-flow IR |
| `opt` | Validate, propagate and fold constants, simplify constant branches, remove unreachable blocks, verify again, and print optimized IR |

## Not available yet

The compiler does not yet support `build`, `run`, `test`, package installation or native executable generation. These commands will be added only when their implementations are ready.
