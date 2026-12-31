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

## Export text source as a visual graph

Convert one top-level, parameterless `void` function into a version-1 `.raphocgraph` document:

```sh
cargo run -p raphoc-compiler -- source-to-graph examples/graph-roundtrip.raphoc > program.raphocgraph
```

The initial exporter supports top-level local declarations, direct variable assignments, function-call statements, `if`/`else`, condition-driven `while`, and void returns. Classes, multiple functions, parameters, `for`, `break`, `continue`, nested local declarations and non-void returns are rejected with an explicit diagnostic. The exported graph can be passed to `graph`, `graph-ir` or `graph-opt`.

## Compile a visual graph

The compiler accepts version-1 `.raphocgraph` JSON files. The initial lowering supports event entry points, typed literals and variables, arithmetic expressions, calls, branches, condition-driven loops, assignments and returns.

Print the generated Raphoc source:

```sh
cargo run -p raphoc-compiler -- graph-source examples/move-forward.raphocgraph
```

Print the shared syntax tree after graph validation, source lowering, parsing, semantic validation and type checking:

```sh
cargo run -p raphoc-compiler -- graph examples/move-forward.raphocgraph
```

Lower the graph AST into control-flow IR and verify it:

```sh
cargo run -p raphoc-compiler -- graph-ir examples/move-forward.raphocgraph
```

Run the IR optimizer, verify the optimized graph module again, and print it:

```sh
cargo run -p raphoc-compiler -- graph-opt examples/move-forward.raphocgraph
```

Persian aliases: `متن-به-گراف`, `گراف-منبع`, `گراف`, `گراف-میانی` and `گراف-بهینه`. The commands inspect and compile the graph; they do not execute external engine calls. Shared execution tails, data-dependent cycles and loop conditions containing value-returning call nodes are currently rejected or unsupported.

## Persian command aliases

Persian source projects may use fully Persian command names:

```sh
raphoc واژه‌ها examples/hello-fa.raphoc
raphoc درخت examples/hello-fa.raphoc
raphoc بررسی examples/hello-fa.raphoc
raphoc میانی examples/hello-fa.raphoc
raphoc بهینه examples/hello-fa.raphoc
raphoc گراف-منبع examples/move-forward.raphocgraph
raphoc گراف examples/move-forward.raphocgraph
raphoc گراف-میانی examples/move-forward.raphocgraph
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
| `graph-source` | Validate a visual graph and print generated Raphoc source |
| `graph` | Lower a visual graph into the shared AST after semantic and type checks |
| `graph-ir` | Lower a visual graph into verified control-flow IR |
| `graph-opt` | Optimize graph-generated IR and verify the optimized result |

## Not available yet

The compiler does not yet support `build`, `run`, `test`, package installation or native executable generation. These commands will be added only when their implementations are ready.


## Language server (editor intelligence)

Build the compiler and start its Language Server Protocol process:

```sh
cargo build --release -p raphoc-compiler
target/release/raphoc lsp
```

On Windows, run `target\\release\\raphoc.exe lsp`. The process communicates with the editor over standard input/output using LSP framing. See the [Language Server guide](language-server.md) for editor configuration, supported completion/hover/signature features, and current limitations.
