# Raphoc Visual

Raphoc Visual is an early browser-based graph editor prototype.

## Open the editor

Open `editor/index.html` in a modern browser. It has no build step or external JavaScript dependencies.

## Implemented prototype interactions

- Persian and English editor interface, with Persian selected by default.
- Add event, branch, loop, variable, math, literal, call and return nodes.
- Drag nodes around the canvas.
- Select nodes and edit their symbols, labels and literal values.
- Change literal output types between number, Boolean and text.
- Connect compatible input and output pins, including call arguments and return values derived from declared signatures.
- Normalize Raphoc numeric types (`int`, `float`, `double`) to the editor's shared numeric pin category.
- Remove selected nodes and their attached connections.
- Save and reopen version-1 `.raphocgraph` documents as JSON.

## Current limitations

- The editor does not execute graphs.
- Graphs are not yet lowered into the compiler syntax tree.
- Node type checking is limited to matching pin labels and basic pin types.
- There is no undo/redo, zoom-to-fit, search, debugger, custom node editor or graph diff.
- Text-to-graph conversion is not implemented.
- The graph format and editor are prototypes and may change before stabilization.

## Data format

See [the graph format specification](../FORMAT.md), [the version-1 JSON schema](../schema/graph-v1.schema.json) and [the sample graph](../../examples/move-forward.raphocgraph).

## Persian interface

Persian labels are stored in [the Persian locale catalog](../locales/fa.json). The Persian source language is intended to use Persian node symbols and Persian-facing library names throughout.
