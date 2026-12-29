# Raphoc Visual

Raphoc Visual is an early browser-based graph editor prototype.

## Open the editor

Open `editor/index.html` in a modern browser. It has no build step or external JavaScript dependencies.

## Implemented prototype interactions

- Persian and English editor interface, with Persian selected by default.
- Add event, branch, loop, variable-read, variable-write, math, literal, call and return nodes.
- Drag nodes around the canvas.
- Select nodes and edit their symbols, labels, literal values and variable types.
- Change literal output types between number, Boolean and text.
- Connect compatible input and output pins, including loop conditions, branch continuation, variable values, and call arguments/return values derived from declared signatures.
- Normalize Raphoc numeric types (`int`, `float`, `double`) to the editor's shared numeric pin category.
- Remove selected nodes and their attached connections.
- Save and reopen version-1 `.raphocgraph` documents as JSON.

## Current limitations

- The editor does not execute graphs directly; use the Rust compiler commands below to validate and inspect supported graphs.
- Graph-to-source and graph-to-AST lowering support an initial subset of graph nodes. Variables can be declared in the document or inferred from variable nodes using their declared type (number by default). The text-to-graph exporter supports a restricted, documented source subset.
- Editor-side node type checking is limited to matching pin labels and basic pin types. Compiler-side graph validation additionally checks node signatures and connection direction/type compatibility. Branch arms can rejoin through the `next` output; loop bodies repeat until the Boolean condition becomes false, then continue through `done`.
- There is no undo/redo, zoom-to-fit, search, debugger, custom node editor or graph diff.
- The graph format and editor are prototypes and may change before stabilization.

## Convert text to a graph

The compiler can export one top-level parameterless `void` function with top-level variables, assignments, calls, `if`/ `else`, `while` and void returns:

```sh
cargo run -p raphoc-compiler -- source-to-graph examples/graph-roundtrip.raphoc > program.raphocgraph
```

Classes, multiple functions, parameters, `for`, `break`, `continue`, nested local declarations and non-void returns are currently rejected.

## Compile a graph

From the repository root:

```sh
cargo run -p raphoc-compiler -- graph-source examples/move-forward.raphocgraph
cargo run -p raphoc-compiler -- graph examples/move-forward.raphocgraph
cargo run -p raphoc-compiler -- graph-ir examples/move-forward.raphocgraph
cargo run -p raphoc-compiler -- graph-opt examples/move-forward.raphocgraph
```

`graph-source` prints generated Raphoc source, `graph` prints the parsed shared AST, `graph-ir` lowers that AST into verified IR, and `graph-opt` optimizes the graph-generated IR and verifies it again. The graph compiler currently supports event entry points, typed literals and variables, arithmetic expressions, calls, branches, loops, assignments and returns. Unsupported or malformed graph connections are rejected with a node-specific error.

## Data format

See [the graph format specification](../FORMAT.md), [the version-1 JSON schema](../schema/graph-v1.schema.json) and [the sample graph](../../examples/move-forward.raphocgraph).

## Persian interface

Persian labels are stored in [the Persian locale catalog](../locales/fa.json). The Persian source language is intended to use Persian node symbols and Persian-facing library names throughout.
