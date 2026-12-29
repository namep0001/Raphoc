# Visual graph document format

The visual editor is planned around a versioned, language-neutral graph document. The first proposed document version is defined by `schema/graph-v1.schema.json`.

- Nodes have stable identifiers, semantic kinds, optional symbols and canvas positions. Literal nodes use `valueType` for number/Boolean/string and optional `numericType` (`int`, `float`, `double`) to preserve numeric source types.
- Pins are named and typed by node definitions.
- Connections identify source and destination node/pin pairs. Branch nodes expose true/false execution paths plus a continuation output; loop nodes expose a Boolean condition, repeated body path and post-loop continuation.
- The graph records the authoring language so the editor can restore the intended labels and source mode.
- Optional graph-level variables declare a name, type and initial value. If omitted, the compiler infers declarations from variable-read/write nodes and initializes them with a type-appropriate default. Explicit graph-level declarations must agree with node-level types.
- The `metadata.imports` array preserves source import paths during text-to-graph export and graph-to-source lowering. `Raphoc.Core` is included as the default runtime import.
- Persian labels are stored in the Persian locale catalog; node symbols in Persian graphs use Persian library and user identifiers.
- The graph is intended to lower into the same typed syntax tree and intermediate representation as text programs.

The browser editor validates graph structure and typed pin connections. Execution nodes can continue after a branch through its `next` pin; each branch arm is emitted before that continuation. Loop bodies repeat while their required Boolean condition remains true. Variable-read and variable-write nodes share a symbol and type; loop nodes require a Boolean condition input. The Rust compiler also validates graph documents and lowers the supported event, call, branch, loop, variable, literal, arithmetic and return nodes into Raphoc source, then parses that source into the shared AST. Use `raphoc graph-source`, `raphoc graph` and `raphoc graph-ir` to inspect each stage. The graph pipeline is an initial subset. The `source-to-graph` exporter supports one top-level parameterless `void` function with top-level variables, assignments, calls, `if`/`else`, `while` and void returns. Full dataflow semantics, classes, multiple functions, parameters, `for`, lossless round-tripping and graph debugging remain unfinished.

## Round-trip policy

Graph-to-text export will be guaranteed only for constructs represented by the graph model. The initial text-to-graph converter rejects unsupported constructs instead of silently dropping them. A future lossless round-trip format must preserve unsupported constructs as opaque source nodes. Saving a graph must be deterministic and versioned.
