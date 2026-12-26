# Raphoc Visual

Raphoc Visual is the planned node-based authoring mode. It is not implemented yet.

## Shared semantic model

A visual graph must lower into the same typed intermediate representation used by text programs. Nodes are not a separate runtime with subtly different behavior.

## Planned node categories

- Entry points and events
- Function calls and returns
- Variables and assignments
- Branches and loops
- Arithmetic and comparisons
- Object construction and member access
- Async operations
- Explicit ownership and resource-lifetime nodes

## Graph document requirements

The eventual format will be versioned JSON with stable node IDs, typed pins, explicit connections, source-language metadata and deterministic serialization. Invalid graphs must produce diagnostics before code generation.

## Round-trip expectations

Graph-to-text export is required for supported constructs. Text-to-graph conversion is best-effort: unsupported constructs remain visible as opaque source nodes rather than being silently discarded.
