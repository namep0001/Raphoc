# Visual graph document format

The visual editor is planned around a versioned, language-neutral graph document. The first proposed document version is defined by `schema/graph-v1.schema.json`.

- Nodes have stable identifiers, semantic kinds, optional symbols and canvas positions.
- Pins are named and typed by node definitions.
- Connections identify source and destination node/pin pairs.
- The graph records the authoring language so the editor can restore the intended labels and source mode.
- Persian labels are stored in the Persian locale catalog; node symbols in Persian graphs use Persian library and user identifiers.
- The graph is intended to lower into the same typed syntax tree and intermediate representation as text programs.

The example `examples/move-forward.raphocgraph` is a format illustration only. The graph validator, editor, graph-to-AST lowering and code generation are not implemented yet.

## Round-trip policy

Graph-to-text export will be guaranteed only for constructs represented by the graph model. Text-to-graph conversion must preserve unsupported constructs as opaque source nodes rather than dropping code. Saving a graph must be deterministic and versioned.
