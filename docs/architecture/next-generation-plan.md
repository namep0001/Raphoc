# Raphoc: next-generation product and architecture plan

> Strategy revision: 2026-12-31. This document records the intended design. A feature described here is a target until its implementation, tests, and specification are merged.

## 1. Product contract

Raphoc is intended to become a general-purpose, natively compiled programming language with four defining capabilities:

1. **C#-familiar application development.** Classes, components, properties, events, and familiar lifecycle patterns make application and Unity-style game scripting approachable.
2. **Native performance with enforceable safety.** The default execution path compiles Raphoc code to optimized native machine code, with an explicit memory and concurrency model.
3. **The Python ecosystem.** Applications can call the real CPython runtime and compatible Python packages, including supported native extension modules, without requiring the Raphoc compiler to reimplement Python.
4. **English, Persian, and visual authoring.** Each authoring mode feeds the same semantic model and compiler pipeline.

The language remains **Raphoc**. English and Persian source are first-class spellings of the same language. Visual graphs are another authoring surface, not a second runtime. Unity and Python are integration targets with explicit boundaries, not reasons to weaken the core language's type or memory rules.

### What the product promises

- A statically checked language with expressive type inference and familiar object-oriented constructs.
- A safe-by-default native execution model, with low-level operations isolated behind explicit unsafe boundaries.
- An optional CPython bridge that exposes the configured Python environment rather than attempting to clone Python.
- A Unity integration that feels familiar to C# Unity developers while keeping UnityEngine ownership and lifecycle under Unity's host.
- A visual editor that compiles to the same typed IR as text programs.
- Reproducible performance measurements and published limits on every performance claim.

The project must label implemented, experimental, and planned capabilities separately. The current repository is still early development and does not yet have a native machine-code backend, implemented ownership checker, CPython bridge, or Unity package.

## 2. Current Raphoc baseline

The audit was performed against `namep0001/Raphoc` `main`, commit `7551e14` (2026-12-31).

### Implemented foundations

- A Rust/Cargo compiler workspace, currently one compiler crate with separate modules for lexing, parsing, semantic analysis, type checking, IR, verification, optimization, interpretation, language-server features, and visual graphs.
- English and Persian keyword vocabularies normalized into a shared syntax model, with Unicode-aware source spans and Persian numeral handling.
- An evolving static checker with primitive typing, local inference, overload and inheritance checks, array typing, and scope checks.
- A control-flow IR with basic blocks, an IR verifier, conservative constant propagation/folding, branch simplification, and unreachable-block pruning.
- A bounded interpreter for a supported subset of verified IR. The interpreter is not native code generation.
- Version-1 JSON graph documents, a browser editor prototype, graph validation, partial graph-to-source/AST lowering, and a restricted text-to-graph exporter.
- An initial stdio LSP with diagnostics, bilingual completion, member completion, semantic tokens, symbols, same-document navigation/rename, highlights, folding, and incremental document synchronization. Cross-file semantic resolution and richer refactoring remain incomplete.
- CI, examples, tutorials, language specifications, a benchmark record, and a stress-test report.

The latest stress report records seven passing interpreter workloads on one GitHub-hosted Linux x86-64 runner. Its timings describe that interpreter and that runner only. They are not native Raphoc-versus-Rust results.

### Important gaps

- No native executable or shared-library backend exists yet.
- The IR is not fully typed or in SSA form; complete call-target binding, layout, and instruction typing remain open.
- Ownership, borrowing, lifetime/origin analysis, and unsafe-boundary enforcement are proposals only.
- The module resolver, generic system, complete language semantics, standard library, package manager, runtime ABI, and debugger are incomplete.
- Python interoperability is a design document only.
- Unity integration is not implemented.
- Visual programming remains a prototype with restricted graph/source round-tripping.

The existing roadmap correctly treats LLVM, Python, memory safety, self-hosting, and production readiness as future work. This strategy revision adds a more explicit architecture and a dependency-ordered product plan.

## 3. Blood audit: what is worth learning

Reference repository: [anomalyco/blood](https://github.com/anomalyco/blood), branch `dev`, inspected 2026-12-31.

Blood is a separate, self-hosted language and compiler project. Its compiler is written in Blood and its documented pipeline includes syntax/ingestion/resolution, type checking, ownership, verification, LLVM code generation, linking, diagnostics, linting, and language-server tooling. Its README describes native and WebAssembly compilation, a first-party standard library and package ecosystem, compile-time code generation, service/effect declarations, structured concurrency, property-based testing, and model checking.

**The public evidence does not establish that Blood is universally faster than Rust.** Blood's README describes a 0.2-second incremental check for a one-line change in its own 3.6-million-line codebase. Its WebAssembly benchmark reports compressed module-size results for six named workloads: 25–27% smaller gzip output for the tested Blood modules than the tested Rust modules. The current benchmark document explicitly says speed figures are being left out until they are measured again. Those are useful engineering results, but neither proves universal runtime superiority.

Blood's own README also labels the project early pre-alpha, warns that compatibility may change before 1.0, and discloses known ownership-checker gaps. The design ideas below should therefore be evaluated and implemented against Raphoc's own specification and tests.

| Blood technique | Raphoc decision | Raphoc implementation direction |
|---|---|---|
| Incremental compiler checks and persistent compiler store | Adopt the concept | Cache compiler queries by source, dependency, compiler version, target, and options; invalidate only affected work. |
| Ownership checking without mandatory lifetime syntax | Adopt the goal; design independently | Infer borrow regions from control flow and origins. Add explicit move, read-view, mutable-view, and linear-resource rules. Require soundness tests before release. |
| Capability/effect-oriented services | Adopt the concept | Let APIs declare required services such as filesystem, clock, random source, network, and process access. Wire concrete providers at application/test roots. |
| Structured concurrency | Adopt | Scoped tasks, deterministic cancellation, join-on-scope-exit, bounded parallelism, and race/all combinators. |
| Compile-time evaluation and generated code | Adopt with strict bounds | Deterministic, sandboxed, resource-bounded compile-time evaluation and typed derive/code-generation facilities. |
| Property testing and model checking | Adopt incrementally | Seeded property tests, input shrinking, replay tokens, state-machine testing, and bounded model checks. |
| Manifest-driven benchmark registry and parity gates | Adopt | Machine-readable suites, output/correctness parity before timing, paired runs, noise controls, and regression thresholds. |
| Native and WebAssembly targets through LLVM | Adopt as a backend strategy | Keep Raphoc's front end and IR language-owned; generate LLVM IR from Raphoc's verified typed IR. |
| CPU tuning, SIMD, PGO, LTO, code-size and allocation profiling | Adopt selectively | Add only where measurements demonstrate an improvement and target compatibility remains explicit. |
| Large batteries-included package ecosystem | Adopt the product goal | Build a coherent standard library and first-party packages in priority order, with versioned APIs and reproducible dependencies. |

### What not to copy

- Do not replace the Raphoc compiler with the Blood compiler.
- Do not make Blood-generated source an intermediate representation for Raphoc.
- Do not vendor Blood's compiler, runtime, or standard library as a hidden dependency.
- Do not copy Blood syntax or its ownership/effect semantics without an explicit Raphoc language-design decision.
- Do not repeat a general claim that either language is faster than Rust without a current, fair, reproducible benchmark suite.

Blood is written in its own language and has its own compiler IR, runtime, package model, and semantic rules. Invoking its compiler from Raphoc would add a second compiler toolchain and a translation boundary without giving Raphoc a well-defined native ABI. Raphoc should target LLVM directly. A future C ABI can allow separately compiled Blood libraries to interoperate if there is a concrete use case; that is optional FFI, not the core backend.

Blood is MIT-licensed and Raphoc is Apache-2.0-licensed. This plan ports engineering ideas, not Blood source code. Any future code reuse must be reviewed separately for license notices, attribution, and compatibility.

## 4. Target compiler architecture

All text and visual inputs must converge on one typed semantic pipeline.

```text
English source ─┐
Persian source ─┼─> Source manager / lexer / parser
Visual graph ───┘                 |
                                  v
                         Shared syntax tree
                                  |
                         Module and name resolver
                                  |
                         Type and generic checker
                                  |
                      Ownership / effects analysis
                                  |
                         Typed high-level IR
                                  |
                      Monomorphization / specialization
                                  |
                       Verified typed SSA/CFG IR
                                  |
                   Optimization and instrumentation
                                  |
                           LLVM IR
                                  |
                   Native targets / WebAssembly
                                  |
                    Raphoc runtime and ABI
```

### Compiler layers

**Front end.** Keep one source manager with exact byte spans, Unicode-aware display columns, original spelling, and normalized identifiers. English and Persian parser modes must produce the same AST and diagnostics model. The visual graph frontend must lower into the same AST/typed IR and report source locations back to graph nodes.

**Resolution and type checking.** Build a real module graph with stable symbol identities, import resolution, visibility, overload binding, generic constraints, and diagnostic recovery. The checker must decide every call target and value type before native code generation. Dynamic or unresolved behavior must be explicit, not guessed by the backend.

**Typed IR.** Replace the current partially typed prototype with a documented, verifier-backed IR. Every value, instruction, call, branch, memory access, and return must carry enough type and control-flow information for validation and code generation. Use SSA or an equivalently rigorous value model, with explicit blocks, terminators, and debug/source locations. Keep the IR compiler-internal until its invariants and serialization policy are stable.

**Optimization.** Start with correctness-preserving passes: constant propagation, dead-code elimination, control-flow simplification, inlining, devirtualization, bounds-check elimination when proven safe, escape analysis, and layout improvements. Add specialization and monomorphization with code-size controls. Vectorization and target-specific SIMD must be benchmarked and preserve specified overflow and floating-point semantics.

**Native backend.** Generate LLVM IR from verified typed Raphoc IR. Use LLVM for target-specific instruction selection, register allocation, and machine-code optimization. Produce executables, static libraries, and shared libraries with debug information and a documented runtime ABI. Keep an interpreter for development, tests, and graph debugging; it is not the production performance path.

**Runtime.** Keep the core runtime small: allocation, panic/error support, process initialization, threads/tasks, synchronization, and platform shims. Ordinary Raphoc code should not require a tracing garbage collector. Any optional managed facilities must be explicit and must not silently change the ownership rules of the core language.

### Incremental compilation

Introduce a content-addressed query graph after module and symbol identities are stable. Cache lexing, parsing, resolution, type checking, IR construction, optimization, and code generation as separate dependency-aware queries. A query key must include every input that can affect its result: source bytes, imported interfaces, compiler build/version, target triple, feature flags, optimization options, and relevant environment/SDK fingerprints.

The compiler must:
- Reuse unaffected results after a local edit.
- Rebuild dependents when a public interface or dependency changes.
- Keep caches outside project trees by default, with inspect/prune controls.
- Support cold, warm, no-op, local-edit, dependency-edit, and clean builds.
- Produce deterministic outputs when timestamps and machine-local paths are not semantically relevant.
- Share the same incremental engine with the LSP, CLI, tests, and editor.

Parallelize independent queries only after cache keys, deterministic diagnostics, and dependency ordering are correct.

## 5. Memory safety, effects, and concurrency

### Ownership and borrowing

The target is safe native code without mandatory garbage collection or hidden reference counting. The initial model should have a small number of understandable categories:

- **Value:** inline/copyable data with explicitly specified copy semantics.
- **Owned:** a value responsible for releasing its resource.
- **View:** temporary immutable access to existing storage.
- **Mutable view:** exclusive temporary access to existing storage.
- **Move:** transfers ownership and invalidates the previous binding.
- **Linear resource:** must be consumed or explicitly released exactly once.

The checker should infer borrow regions and end a borrow at its last valid use where control-flow analysis proves that safe. The language should avoid exposing lifetime parameters in ordinary application code as a design goal, but diagnostics must remain conservative: convenience never overrides soundness. Shared mutable state requires an explicit synchronization or shared-ownership abstraction. Reference counting is opt-in, not the default for every object.

Unsafe operations belong inside explicit unsafe blocks/modules with narrow FFI and runtime boundaries. There must be a documented safety contract and test coverage for every compiler operation that can create or extend a borrow.

### Capabilities and effects

Functions and services should declare which external capabilities they require. Initial built-in capabilities should cover filesystem, network, process, environment, clock, randomness, standard I/O, database access, and scheduler access.

The application entry point and tests wire providers. Tests can substitute deterministic clocks, random sources, in-memory filesystems, fake network services, and deterministic schedulers without global mutable test hooks. A dependency's declared capabilities and FFI permission must be inspectable and lockfile-controlled.

The exact surface syntax is a language-design decision. Blood's `needs`/`provide` names are reference concepts, not a requirement to copy its syntax.

### Structured concurrency

Tasks belong to lexical scopes. Leaving a scope must join or cancel children according to documented rules; cancellation must propagate predictably. Provide bounded parallel loops, channels, cancellation tokens, timeouts, and race/all combinators. Tests must be able to run tasks under a deterministic scheduler and virtual clock.

## 6. Python interoperability

The correct target for broad Python compatibility is **embedding the real CPython runtime**, not reimplementing Python semantics in the Raphoc compiler.

The bridge should support:
- Selecting and pinning a CPython version per project.
- Discovering and locking a project's Python environment and package versions.
- Importing ordinary Python modules using the configured interpreter.
- Loading compatible CPython extension modules and platform wheels where their ABI and native dependencies are available.
- Calling Python functions and classes from Raphoc, with Python exceptions translated into explicit Raphoc error values.
- Exporting selected Raphoc functions/types to Python through a documented binding layer.
- Explicit ownership and conversion rules for strings, numbers, arrays, buffers, objects, exceptions, and callbacks.
- Optional zero-copy buffer views when lifetime, mutability, and pinning rules can be proved.
- Correct GIL/interpreter-thread handling and shutdown ordering.

Python remains an optional runtime dependency. A project that does not enable Python must not pay its startup or deployment cost. Python calls, dynamic dispatch, and conversions are boundary costs; performance-sensitive loops should stay in statically typed Raphoc code and cross the boundary in coarse-grained operations.

"Full Python capabilities" means access to the configured CPython interpreter and compatible package ecosystem, subject to Python version, OS, CPU architecture, wheel availability, and native dependency constraints. It does not mean every Python package is installable on every target, nor that Python code runs at native Raphoc speed.

## 7. Unity and C#-familiar development

Raphoc should make Unity-style scripts feel natural, while remaining honest about Unity's existing managed host.

### Language experience

Preserve the class-oriented, C#-familiar style: classes, methods, properties, fields, access modifiers, constructors, attributes/annotations, events, and familiar component lifecycle naming. Design a first-party `Raphoc.Unity` facade for common concepts such as behaviours, transforms, vectors, input, time, serialization, and scene objects.

The intended authoring experience may look like this; it is illustrative and does not describe currently supported syntax:

```raphoc
public class Player : RaphocBehaviour
{
    public float Speed = 5.0;

    void Start()
    {
        Log.Write("Player ready");
    }

    void Update(float deltaTime)
    {
        Transform.Translate(Vector3.Forward * Speed * deltaTime);
    }
}
```

Do not claim that Raphoc can compile arbitrary C# or directly replace Unity's C# scripting runtime. UnityEngine objects, editor APIs, scene serialization, and lifecycle ownership remain controlled by Unity.

### Integration architecture

Start with a Unity package containing:
1. A C# host/adapter that registers Raphoc components and forwards Unity lifecycle callbacks.
2. Generated bindings and a stable C ABI for Raphoc native code.
3. Editor integration for diagnostics, build invocation, component metadata, and source navigation.
4. Serialization rules for exposed fields and inspector-compatible values.
5. Per-platform native plugin builds and a clear compatibility matrix.

Begin with a limited Editor/desktop platform matrix. Add IL2CPP, mobile, WebGL, consoles, and other restricted targets only after packaging, AOT, linker stripping, threading, and native-plugin rules are verified. An interpreter/debug mode may aid editor iteration, but release performance claims must measure the native path.

## 8. Standard library and developer experience

Build a coherent first-party library before attempting an enormous package catalog.

**Core first:** strings and Unicode, arrays and collections, option/result types, formatting, files, paths, processes, environment, time, random, math, JSON, logging, testing, and memory utilities.

**Next:** networking, HTTP, cryptography through audited system providers, compression, databases, serialization, command-line parsing, terminal UI, and image/audio utilities.

**Developer tools:** stable CLI, formatter, package manager and lockfile, LSP, debugger, profiler, test runner, documentation generator, project templates, and cross-platform installers. Editor quality should be shared through the LSP rather than implemented separately for every IDE.

Package resolution must be reproducible and secure: pinned versions, content hashes, dependency provenance, explicit capabilities, optional FFI permission, and clear native build requirements.

## 9. Performance engineering

### Performance objective

Raphoc's ambition is to compete with and, on selected workload classes, outperform optimized Rust programs. That is a research and engineering target, not a current result or a universal guarantee. The current Raphoc interpreter measurements cannot be compared to native Rust and must never be presented as such.

### Required benchmark matrix

Maintain a manifest-driven suite with equivalent Raphoc and Rust implementations for:
- Integer and floating-point arithmetic, loops, branches, and function calls.
- Arrays, strings, collections, parsing, sorting, hashing, and compression.
- Allocation-heavy workloads and memory bandwidth.
- Parallel work, task scheduling, synchronization, and channels.
- File and network I/O.
- WebAssembly runtime throughput and compressed module size.
- Compiler cold build, no-op build, one-file edit, dependency edit, memory use, and binary size.

Every comparison must record the source revision, compiler versions, CPU, OS, target triple, flags, libraries, input corpus, warmups, sample count, and raw measurements. Require output/semantic parity before timing. Use paired/interleaved runs, multiple samples, noise checks, medians and dispersion. Store machine-specific baselines separately. Inconclusive results stay inconclusive.

Blood's benchmark runner is a useful reference for declarative suite metadata, parity checks before timing, paired runs, and regression reports. Raphoc should implement an independent runner suited to its own toolchain.

### Optimization ladder

1. Correct typed IR and a trustworthy LLVM backend.
2. Release optimization, inlining, devirtualization, bounds-check elimination, and layout improvements.
3. Target-aware CPU selection with a portable generic target.
4. SIMD/vectorization for measured hot paths.
5. Thin/full LTO and PGO as explicit build options.
6. Allocation and copy profiling, peak memory, startup, executable-size tracking.
7. Incremental compiler caching and parallel compilation.

Every optimization must preserve specified integer overflow, floating-point, memory, and concurrency semantics. Correctness gates cannot be disabled to make a benchmark faster.

## 10. Brand and product positioning

Keep the name **Raphoc** and the existing dark-ink / cyan / violet identity. Redesign the mark as three source paths converging into one forward-moving execution path. The symbol represents English, Persian, and visual authoring sharing one compiler and one native output.

**New tagline:** "Write naturally. Build natively."

**Product description:** "Raphoc is a general-purpose language designed for native performance, C#-familiar application development, and direct access to the Python ecosystem—with first-class English, Persian, and visual authoring."

Public copy must use "designed for" or "planned" for native, Unity, Python, and ownership capabilities until those features pass their implementation gates. Do not borrow Blood's name, logo, visual identity, or slogans.

## 11. Dependency-ordered roadmap

The roadmap is organized around technical prerequisites, not arbitrary calendar promises.

| Phase | Deliverable | Exit gate |
|---|---|---|
| 0. Product and spec baseline | Freeze the core language scope, update docs/branding, record actual implementation status, and establish conformance fixtures. | README, spec, roadmap, and compiler behavior agree. |
| 1. Complete front end | Complete grammar, module/package resolution, symbol identity, overload binding, generics, diagnostics, and LSP integration. | Conformance suite covers the supported language; no unresolved calls reach typed IR. |
| 2. Typed IR and safety | Typed SSA/CFG IR, full verifier, ownership/borrow checker, unsafe boundary, effects/capabilities. | Verifier rejects malformed modules; ownership/effect tests include adversarial and fuzzed cases. |
| 3. Native backend | LLVM IR generation, runtime ABI, linker, debug symbols, executables/shared libraries. | Cross-platform native conformance tests pass; interpreter and native results agree. |
| 4. Build and package system | Incremental query engine, persistent store, package resolver, lockfiles, deterministic caching. | Cold/warm/no-op/local-edit/dependency-edit builds are measured and correct. |
| 5. Runtime and standard library | Core APIs, structured concurrency, deterministic services, property-based testing and profiling. | Standard-library conformance, cancellation, race, and replay tests pass. |
| 6. Python bridge | Optional embedded CPython, environment lock, exception/ownership conversion, extension-module tests. | A real test matrix imports supported packages and verifies calls, buffers, callbacks, and shutdown. |
| 7. Unity integration | Unity package, C# host adapter, generated bindings, serialization, native plugin builds. | Sample game works on each explicitly supported Unity/OS/backend combination. |
| 8. Visual authoring | Typed graph semantics, complete node coverage, source/graph round-tripping, debugging and LSP/editor integration. | Equivalent text and graph projects produce equivalent typed IR and behavior. |
| 9. Targets and optimization | WebAssembly, CPU targets, SIMD, LTO/PGO, profiler and regression gates. | Public benchmark suite reproduces results and reports all target constraints. |
| 10. Self-hosting | Port compiler subsystems to Raphoc after the language and standard library are complete. | Two-stage bootstrap is reproducible and the Rust bootstrap is no longer required for normal releases. |
| 11. Raphoc 1.0 | Stable specification, ABI, package policy, security review, installers and full documentation. | Release criteria pass on the supported platform matrix. |

### Immediate work order

1. Keep the current Rust compiler and LSP stable; avoid a premature rewrite.
2. Finish symbol resolution and type-checking contracts.
3. Design typed IR before implementing the LLVM backend.
4. Specify ownership/effects alongside typed IR so the backend never has to guess safety rules.
5. Build the benchmark harness before optimization claims.
6. Implement native compilation.
7. Add incremental build caching, runtime libraries, and package tooling around stable compiler identities.
8. Build Python and Unity as optional, tested integrations.
9. Mature visual authoring and cross-platform targets.
10. Begin self-hosting only after the language can build real applications.

## 12. Non-goals and decision rules

- No universal "faster than Rust" claim without broad, current evidence.
- No promise that Python code itself executes at Raphoc-native speed.
- No claim of arbitrary C# source compatibility or universal Unity platform support.
- No second compiler in the core pipeline merely to reuse another language's backend.
- No unsafe optimization that bypasses type, ownership, or IR verification.
- No self-hosting rewrite before the language, runtime, and build system are mature.
- No marketing description that labels a roadmap item as implemented.

When a feature is proposed, record its user benefit, semantic cost, compiler/runtime cost, security implications, cross-platform constraints, tests, and measurable acceptance criteria before implementation.
