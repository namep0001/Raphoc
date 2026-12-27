# Raphoc roadmap

This roadmap distinguishes implemented work from design goals. A feature is not complete merely because it appears in the specification.

## Milestone 0 — Project foundation

- [x] Establish project identity and repository structure.
- [x] Record English, Persian and visual authoring as first-class goals.
- [x] Define an initial Persian keyword vocabulary.
- [x] Add an initial Rust compiler workspace and source-normalization command.
- [x] Add automated tests and continuous integration.

## Milestone 1 — Language front end

- [x] Initial Unicode-aware lexer with line and column spans (partial grammar coverage).
- [x] Initial parser and syntax tree for imports, classes, fields, methods, parameters, blocks, variables, return, if, while and basic expressions (not complete).
- [x] Initial English and Persian keywords mapped to the same syntax tree.
- [ ] Complete diagnostic localization and source-span reporting (early Persian diagnostics exist).
- [ ] Complete imports, namespaces, functions, variables and control flow (initial subset exists).

## Milestone 2 — Type system

- [ ] Complete static type system and inference (initial primitive-expression and local inference checks, inheritance and overload resolution exist).
- [ ] Classes, structs, interfaces and generics.
- [ ] Pattern matching and exhaustive checks.
- [ ] Ownership, borrowing and lifetime analysis.
- [ ] Clear rules for unsafe operations.

## Milestone 3 — Native compiler

- [x] Initial control-flow intermediate representation, AST lowering, structural verification and conservative constant optimization (cross-block propagation for immutable temporaries, CFG dominance, return-value presence contracts, constant-branch simplification and unreachable-block pruning; untyped prototype with no executable backend).
- [ ] Typed IR and instruction-level type verification.
- [ ] LLVM backend and optimization pipeline.
- [ ] Native executable and library output.
- [ ] Cross-platform target support.
- [ ] Debug information and profiler integration.
- [ ] Reproducible performance benchmarks.

## Milestone 4 — Standard library and packages

- [ ] Collections, strings, files, processes and networking.
- [ ] Concurrency and asynchronous I/O.
- [ ] Package manager, lockfiles and registry format.
- [ ] Documentation generation.
- [ ] Stable foreign-function interface.

## Milestone 5 — Python interoperability

- [ ] CPython embedding and calling convention.
- [ ] Python package environment discovery.
- [ ] Native extension compatibility investigation.
- [ ] Explicit conversion and ownership rules.
- [ ] Packaging and deployment story.

## Milestone 6 — Visual programming

- [x] Initial versioned graph document format and JSON schema.
- [ ] Complete typed data and execution pins (the editor prototype has basic pin-type matching).
- [x] Initial event, branch, loop, call, return, variable, literal and arithmetic nodes in the browser prototype.
- [ ] Full graph validation and diagnostics (basic document checks exist in the editor).
- [ ] Graph-to-AST lowering.
- [ ] Text-to-graph support for representable constructs.
- [x] First browser-based visual editor prototype with node creation, dragging, connections, inspection and JSON save/load.
- [ ] Production editor, compiler integration and graph debugging.

## Milestone 7 — Production readiness

- [ ] Language and compiler conformance suites.
- [ ] Security review and fuzzing.
- [ ] Stable ABI and semantic versioning policy.
- [ ] Installer and platform distribution.
- [ ] Full reference, tutorials and migration guides.
- [ ] Release candidate feedback cycle.

## Current truth

The project is in early front-end, type-system, control-flow IR and visual-editor development. The IR has no execution backend. Native code generation, complete language semantics, ownership checking, Python interoperability and production tooling remain unfinished.
