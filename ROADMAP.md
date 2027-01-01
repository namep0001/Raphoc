# Raphoc roadmap

> Development rule: milestones must represent integrated, user-facing capabilities across all applicable layers. Do not split a coherent feature into trivial standalone progress steps. See [DEVELOPMENT_RULES.md](DEVELOPMENT_RULES.md).

This roadmap distinguishes implemented work from design goals. A feature is not complete merely because it appears in the specification.


## Strategic redesign — next-generation Raphoc

Raphoc's product direction is now explicitly centered on native performance, C#-familiar application development, CPython ecosystem interoperability, and first-class English, Persian, and visual authoring. All source modes must converge on one verified typed IR and one compiler pipeline.

The detailed architecture, Blood audit, integration designs, branding direction, acceptance gates, and implementation dependencies are in [the next-generation plan](docs/architecture/next-generation-plan.md).

### Priority sequence

1. Complete language semantics, module resolution, symbol identity, and LSP diagnostics.
2. Build a fully typed, verified SSA/CFG IR; bind every call target before code generation.
3. Specify and implement ownership/borrowing, explicit unsafe boundaries, and capability/effect checking.
4. Build the LLVM native backend and a stable runtime ABI.
5. Add content-addressed incremental compilation, package resolution, lockfiles, and reproducible builds.
6. Build the core standard library, structured concurrency, deterministic services, property testing, and profiling.
7. Add the optional CPython bridge and Unity integration as independently tested packages.
8. Complete visual graph semantics and cross-platform native/WebAssembly targets.
9. Begin self-hosting only after the language and runtime are capable of building real projects.

### Blood-inspired engineering decisions

- Adopt incremental compiler queries, persistent caching, ownership analysis, capability-based services, structured concurrency, compile-time derives, property testing, model checking, and manifest-driven benchmark parity gates.
- Implement these ideas using Raphoc's own language specification, compiler IR, runtime, and test suite.
- Keep LLVM as the direct native backend. Do not route Raphoc through the Blood compiler or make Blood a required build dependency.
- Do not claim universal speed superiority over Rust. Blood's current published evidence includes a 25–27% smaller compressed WebAssembly result for six specific workloads; its benchmark README currently withholds speed figures pending remeasurement.

### Current implementation boundary

The current compiler remains a Rust/Cargo implementation with a partial type checker, partially typed internal IR, bounded interpreter, LSP, and visual prototype. Native code generation, ownership/effect checking, full CPython interoperability, and Unity integration remain planned work. Existing interpreter benchmark results must not be used as native-language performance comparisons.

## Milestone 0 — Project foundation

- [x] Establish project identity and repository structure.
- [x] Record English, Persian and visual authoring as first-class goals.
- [x] Define an initial Persian keyword vocabulary.
- [x] Add an initial Rust compiler workspace and source-normalization command.
- [x] Add automated tests and continuous integration.

## Milestone 1 — Language front end

- [x] Initial Unicode-aware lexer with line and column spans (partial grammar coverage).
- [x] Initial parser and syntax tree for imports, classes, fields, methods, parameters, blocks, variables, return, if, while, do-while, for loops, conditional expressions and basic expressions (not complete).
- [x] Initial English and Persian keywords mapped to the same syntax tree.
- [ ] Complete diagnostic localization and source-span reporting.
- [x] Initial stdio Language Server Protocol process with incremental/full-document sync, bilingual keyword and document-identifier completion, compiler-backed live diagnostics, keyword hover, and basic signature help.
- [x] Handle LSP UTF-16 positions for Unicode source text.
- [ ] Scope-aware completion, imported-symbol lookup, overload-aware signatures, cross-file navigation, code actions, quick fixes, and formatting.
- [x] Initial semantic tokens, document symbols, and same-document lexical go-to-definition, references, and rename support in the language server (scope-aware resolution remains incomplete).
- [x] Delimiter diagnostics report Unicode-aware positions for mismatched and unclosed delimiters, unterminated quoted literals and block comments.
- [ ] Complete imports, namespaces, functions, variables and control flow.

## Milestone 2 — Type system

- [ ] Complete static type system and inference (initial primitive-expression and local inference checks, inheritance, overload resolution, nested array type declarations, contextual empty-array literals, array overload selection, lexical control-body scopes, integer indexing checks and mutable-array invariance exist).
- [x] Reject unresolved local value identifiers and unknown members on locally known types even when imports are present; preserve provisional external static API and imported-call compatibility until a real module resolver exists.
- [x] Reject duplicate type declarations, duplicate member names, duplicate overload signatures (including bilingual built-in aliases), and duplicate parameter names.
- [x] Check non-void return coverage and definite assignment across sequential blocks, constant and unknown conditional branches, and literal-infinite loops; nested-loop and unreachable-branch breaks do not escape their owning loop.
- [x] Interface method and property contracts with implementation-signature/accessor validation, inherited interface contracts, multiple interface implementation alongside single class inheritance, transitive interface assignability, inherited base-class implementations, and concrete-type runtime dispatch through interface references.
- [x] Static method declarations, class-qualified calls, unqualified calls within class methods, overload selection, and static/instance receiver restrictions in the interpreter.
- [x] Struct value semantics in the interpreter: independent value copies on local assignment, field assignment, argument passing, returns, nested struct fields, and array element boundaries; class and array reference identity remains shared; structs can implement multiple interfaces.
- [ ] Complete class, struct, and generic semantics, including access control, generic constraints, static fields/properties, and remaining class/struct edge cases.
- [ ] Pattern matching and exhaustive checks.
- [ ] Ownership, borrowing and lifetime analysis.
- [ ] Clear rules for unsafe operations.

## Milestone 3 — Native compiler

- [x] Initial control-flow IR, AST lowering, structural verification and conservative constant optimization (dominance, return contracts, cross-block constant propagation and unreachable-block pruning).
- [x] Reject duplicate function signatures in verified IR modules, canonicalizing bilingual built-in parameter type aliases while preserving distinct overloads.
- [x] Check direct-call argument counts and reject known argument types incompatible with the uniquely arity-matched function parameters.
- [x] Initial verified-IR interpreter for scalar expressions, direct overload dispatch, branches, loops, arrays, supported constructors/methods, auto-property storage and console output; bounded execution prevents runaway programs.
- [x] Checked signed 64-bit integer arithmetic with explicit overflow diagnostics for addition, subtraction, multiplication, division, remainder and unary negation; division by zero is rejected.
- [x] Integer bitwise AND/OR/XOR/complement and signed shifts, including compound assignment, with integer-only type checking, verified-IR validation, and bounded interpreter execution.
- [x] Decimal, binary, octal and hexadecimal signed 64-bit integer literals with validated separators, Persian digit normalization, range checking and minimum-value support.
- [x] Decode common string/character escapes and Unicode scalar escapes (`\\u{HEX}`), with lexer support for escaped Unicode character literals and invalid-scalar rejection.
- [x] Initial repeatable interpreter benchmark command with warm-up, five samples, and min/median/max reporting; wired into release CI.
- [ ] Add a full benchmark suite covering compiler phases, memory use, representative workloads and cross-platform baselines.
- [ ] Complete interpreter semantics, overload target binding, object initialization, runtime diagnostics and test harness.
- [ ] Fully typed IR with type information for every value and instruction.
- [ ] Complete instruction, call-signature, return-type and control-flow type verification (current checks cover known constants, conservatively inferred locals, unary/binary expression results, direct-call arity and known argument compatibility, overload return-type inference when known arguments uniquely select a primitive signature, primitive call results, primitive array element types through local stores/loads and indexed reads, fixpoint propagation across dependent expressions and nested array literals, and known indexed-array assignment compatibility; full value typing and complete call-target binding remain unfinished).
- [ ] LLVM backend and optimization pipeline.
- [ ] Native executable and library output.
- [ ] Cross-platform targets, debug information and reproducible benchmarks.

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
- [ ] Complete typed data and execution pins.
- [x] Initial event, branch, loop, call, return, variable, literal and arithmetic nodes in the browser prototype.
- [x] Initial compiler-side graph JSON validation and graph-to-source/AST lowering for event, call, branch, loop, variable, literal, arithmetic and return nodes; route the generated source through the shared parser, semantic checks and type checker.
- [x] Initial bilingual text-to-graph export for a single top-level parameterless `void` function with variables, assignments, calls, `if`/ `else`, `while` and void returns; preserve imports and numeric literal types, then validate exported graphs through the shared parser and verified/optimized IR pipeline.
- [ ] Complete graph dataflow semantics, full-language graph/text conversion, class and function support, lossless round-tripping and graph debugging.
- [x] Browser editor prototype with node creation, dragging, connections, inspection and JSON save/load.
- [x] Validate imported graph structure, node signatures, pin compatibility, and single-connection input constraints.
- [x] Derive call argument and return pins from declared signatures; normalize primitive numeric types to shared graph pin categories.
- [x] Add compiler CLI commands for generated graph source, the shared AST and verified IR; run the sample graph through CI.
- [ ] Production editor, compiler integration and graph debugging.

## Milestone 7 — Raphoc self-hosting and compiler independence

- [ ] Freeze and document the complete Raphoc 1.0 language specification before bootstrapping.
- [ ] Implement the Raphoc standard library and runtime primitives required to write compiler software.
- [ ] Port compiler subsystems into Raphoc in stages, beginning with utilities, diagnostics, source management and command-line tooling.
- [ ] Implement a Raphoc lexer and parser capable of compiling the full supported Raphoc language.
- [ ] Implement name resolution, type checking, typed IR, verification and optimization in Raphoc.
- [ ] Implement native code generation, linking and executable production from the Raphoc compiler.
- [ ] Build the Raphoc compiler using the existing bootstrap compiler, then rebuild it using the newly built Raphoc compiler.
- [ ] Verify bootstrap reproducibility: compiler A builds compiler B, compiler B builds compiler C, and B/C outputs are equivalent under a documented reproducibility policy.
- [ ] Remove the Rust compiler as a required component of the normal Raphoc compiler build and release path.
- [ ] Keep Rust only as an optional implementation/bootstrapping aid until the self-hosted toolchain is independently validated; document any remaining Rust dependencies explicitly.

## Milestone 8 — Production readiness

- [ ] Language and compiler conformance suites.
- [ ] Security review and fuzzing.
- [ ] Stable ABI and semantic versioning policy.
- [ ] Installer and platform distribution.
- [ ] Full reference, tutorials and migration guides.
- [ ] Release candidate feedback cycle.

## Incremental compiler and build system

- [ ] Introduce stable module and symbol identities before caching semantic results.
- [ ] Add a dependency-aware query graph for lexing, parsing, resolution, type checking, IR, optimization, and code generation.
- [ ] Add content-addressed cache keys covering source, dependency interfaces, compiler version, target, options, and relevant toolchain fingerprints.
- [ ] Reuse unaffected compiler results after local edits and rebuild dependents after public interface changes.
- [ ] Store caches outside project directories by default, with inspect, prune, and size-limit commands.
- [ ] Benchmark cold, warm, no-op, local-edit, and dependency-edit build paths.
- [ ] Share the incremental engine between the CLI, LSP, tests, and editor.

## Unity and C#-familiar integration

- [ ] Preserve C#-familiar class, method, property, field, constructor, and attribute/annotation authoring.
- [ ] Design a `Raphoc.Unity` facade for behaviours, lifecycle callbacks, transforms, vectors, time, input, scene objects, and serialization.
- [ ] Build a Unity C# host adapter and generated bindings over a documented Raphoc C ABI.
- [ ] Add Unity Editor diagnostics, build integration, component metadata, and source navigation.
- [ ] Validate native plugin packaging, AOT, IL2CPP, linker stripping, threading, and serialization per supported platform.
- [ ] Publish a verified platform compatibility matrix; do not claim arbitrary C# source compatibility.

## Blood-inspired runtime and language services

- [ ] Specify safe ownership, borrowing, explicit moves, linear resources, and narrow unsafe boundaries.
- [ ] Add capability/effect declarations for filesystem, network, process, environment, clock, randomness, I/O, and scheduler services.
- [ ] Add scoped tasks, cancellation, deterministic scheduling, bounded parallel work, and join-on-scope-exit.
- [ ] Add deterministic service providers for tests, seeded property testing, input shrinking/replay, and bounded model checks.
- [ ] Add resource-bounded compile-time evaluation and typed derive/code-generation facilities.
- [ ] Require verifier, soundness, fuzz, and conformance tests for every safety-related feature.

## Performance engineering

- [x] Establish a performance policy that separates interpreter measurements from native-language comparisons.
- [x] Define reproducible benchmark requirements and performance release gates.
- [ ] Add compiler-phase benchmarks for lexing, parsing, semantic analysis, type checking, IR construction and optimization.
- [ ] Add native runtime benchmarks for arithmetic, branches, calls, arrays, strings, allocation, I/O and concurrency.
- [ ] Add equivalent Rust comparison programs and publish raw, machine-specific results.
- [ ] Implement and benchmark the LLVM native backend with documented optimization configurations.
- [ ] Track startup time, peak memory, executable size and incremental build latency.
- [ ] Add performance regression reporting without weakening correctness or safety checks.

## Language independence and self-hosting rule

Raphoc is its own programming language. Rust is an implementation and temporary bootstrapping tool, not the language's semantic foundation or permanent compiler requirement. The language specification, grammar, type rules, runtime behavior, standard library and tooling must be defined by Raphoc itself. Do not copy Rust syntax, semantics, ownership rules or runtime behavior by default; adopt a feature only through an explicit Raphoc design decision and specification.

The project must reach a complete, stable Raphoc language and a usable compiler before the compiler is rewritten in Raphoc. Self-hosting is a later milestone, not a shortcut around completing the language. The first self-hosted compiler must compile real Raphoc projects and must be able to rebuild itself through a documented, repeatable bootstrap process.

## Persian-first language rule

Persian source mode must be fully usable without English keywords, type names, standard-library identifiers, compiler commands, diagnostics or documentation being required in user-facing code and workflows. When a technical concept has no clear, natural Persian equivalent, the project must coin a Persian term rather than expose the English term as the permanent user-facing vocabulary. Every coined term must have a precise definition, rationale, consistent spelling and tests, and must be recorded in the Persian glossary. English may remain an alternative source spelling; it must not be a dependency of Persian source mode.

## Current truth

Raphoc remains in early front-end, type-system, control-flow IR, language-server, and visual-editor development. The main branch includes bilingual completion, member completion, semantic tokens, document symbols, same-document lexical navigation/references/rename, document highlights/folding, and incremental LSP document synchronization. The compiler still has no native backend, complete typed IR, ownership checker, capability/effect checker, package manager, CPython bridge, or Unity integration. The bounded interpreter and its stress timings are not native performance measurements. The visual graph compiler now validates version-1 JSON, lowers its implemented node subset into source, parses it into the shared AST, and can emit verified IR; full graph semantics and text/graph round-tripping remain unfinished. The IR has conservative constant-derived and local type propagation, including primitive array element tracking through local stores/loads and checks for known indexed-array assignment values; it is not fully typed. An initial bounded interpreter now executes a useful subset of verified IR, but it is not a native backend and does not yet support all language constructs. Native code generation, complete language semantics, ownership checking, Python interoperability and production tooling remain unfinished.
