# Raphoc

<p align="center">
  <img src="assets/brand/raphoc-wordmark.svg" width="520" alt="Raphoc — Power, Speed, Reliability">
</p>

<p align="center">
  <strong>A general-purpose language designed for native performance, C#-familiar development, and the Python ecosystem.</strong>
</p>

<p align="center">
  <a href="https://github.com/namep0001/Raphoc/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/namep0001/Raphoc/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/License-Apache%202.0-blue.svg"></a>
  <img alt="Language: Rust" src="https://img.shields.io/badge/compiler-Rust-orange.svg">
  <img alt="Project status: Early development" src="https://img.shields.io/badge/status-early%20development-yellow.svg">
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#language-at-a-glance">Language</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#project-status">Status</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="docs/architecture/next-generation-plan.md">Architecture plan</a> ·
  <a href="docs/">Documentation</a>
</p>

---

## Overview

Raphoc is a general-purpose language project with four defining goals: C#-familiar application development, native machine-code performance, access to the CPython ecosystem, and first-class English, Persian, and visual authoring.

- **English and Persian source** — two first-class vocabularies mapped to one semantic model, with Unicode-aware tooling and a Persian right-to-left authoring experience.
- **Visual programs** — typed graphs intended to compile through the same parser, type checker, and IR as text programs.
- **C#-familiar development** — class-oriented syntax and a planned Unity integration layer for component-based game scripting.
- **Python interoperability** — a planned optional bridge to the real CPython runtime and compatible Python packages.
- **Native performance** — a planned LLVM backend, verified typed IR, and an enforceable ownership and concurrency model.

The compiler is currently written in Rust. The repository has an evolving front end, partial type checker, verified control-flow IR, conservative optimizer, bounded interpreter, initial LSP, and visual graph prototype. **Native code generation, ownership checking, CPython interoperability, and Unity integration are not implemented yet.**

The redesigned architecture and implementation order are documented in the [next-generation plan](docs/architecture/next-generation-plan.md).

## Language at a glance

### English

```raphoc
using Raphoc.Core;

public class Player : Entity
{
    public float Speed = 5.0;

    void Start()
    {
        Console.WriteLine("Player ready");
    }
}
```

### Persian

```raphoc
استفاده از رافوک.پایه؛

همگانی رده بازیکن : موجودیت
{
    همگانی اعشاری سرعت = ۵٫۰؛

    تهی آغاز()
    {
        چاپ("بازیکن آماده شد")؛
    }
}
```

Both source vocabularies are normalized into a shared syntax model. The compiler retains source locations and original spelling for diagnostics and tooling. Persian mode is designed to use Persian keywords and library names rather than requiring English aliases.

### Current implemented capabilities

| Area | Current implementation |
|---|---|
| Source languages | English and Persian keyword vocabularies |
| Unicode | Unicode identifiers, Persian and Arabic-Indic digits, Unicode-aware source columns |
| Front end | Lexer, parser, AST, delimiter checks and semantic validation |
| Type checking | Primitive expressions, local inference, overload resolution, inheritance checks and array typing |
| Intermediate representation | Basic blocks, control-flow lowering, structural verification and conservative constant optimization |
| Runtime | Bounded interpreter for supported scalar operations, calls, branches, loops, arrays and selected object features |
| Visual programming | Versioned JSON graphs, compiler-side validation, initial source-to-graph export, graph-to-source/AST lowering, and verified/optimized graph IR output |
| Editor tooling | Initial stdio LSP with bilingual keyword/identifier completion, live diagnostics, keyword hover and basic signature help |\n| Tests | Rust unit tests and CI checks for examples, editor syntax, JSON assets and release builds |

## Quick start

### Requirements

- Rust stable toolchain
- Cargo (included with Rust)

### Build

```sh
git clone https://github.com/namep0001/Raphoc.git
cd Raphoc
cargo build --workspace
```

### Run a program

```sh
cargo run -p raphoc-compiler -- run examples/hello-fa.raphoc
```

### Check a program

```sh
cargo run -p raphoc-compiler -- check examples/hello-en.raphoc
cargo run -p raphoc-compiler -- check examples/hello-fa.raphoc
```

### Inspect tokens and syntax

```sh
cargo run -p raphoc-compiler -- tokens examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- parse examples/hello-fa.raphoc
```

### Inspect and optimize IR

```sh
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- opt examples/hello-fa.raphoc
```

### Convert text source to a visual graph

```sh
cargo run -p raphoc-compiler -- source-to-graph examples/graph-roundtrip.raphoc > program.raphocgraph
```

### Compile a visual graph

```sh
cargo run -p raphoc-compiler -- graph-source examples/move-forward.raphocgraph
cargo run -p raphoc-compiler -- graph examples/move-forward.raphocgraph
cargo run -p raphoc-compiler -- graph-ir examples/move-forward.raphocgraph
cargo run -p raphoc-compiler -- graph-opt examples/move-forward.raphocgraph
```

### Run the interpreter benchmark

```sh
cargo run --release -p raphoc-compiler -- bench examples/run-en.raphoc 1000
```

The benchmark command reports five measured samples after warm-up. It measures the current IR interpreter, not native machine-code performance.

For the supported commands, entry-point rules, and current limitations, see the [CLI guide](docs/usage/cli.md).

## Project status

<blockquote>
  <strong>Early development — not production-ready.</strong>

  Raphoc currently compiles and executes a defined subset of its language through a verified IR interpreter. The project does not yet generate native executables. Features described as future goals in the specification or roadmap must not be interpreted as implemented compiler functionality.
</blockquote>

### Implemented foundations

- Bilingual lexical and syntax foundations.
- Initial static checking, including overload resolution and array type rules.
- Verified control-flow IR and conservative constant optimization.
- A bounded interpreter with runtime protections.
- English and Persian examples, tutorials, language specifications, and CI validation.
- A bilingual visual editor prototype, versioned graph schema, compiler-side graph validation, and initial graph-to-AST/verified-IR integration.

### Major work remaining

- Complete grammar, module resolution, diagnostics, and static type-system soundness.\n- Complete language-server intelligence, semantic highlighting, navigation, refactoring, quick fixes, and editor integrations.
- Fully typed IR and complete instruction/call/control-flow verification.
- Complete runtime semantics and comprehensive conformance testing.
- Native backend, executable output, debug information, and cross-platform distribution.
- Ownership, borrowing, lifetime analysis, and a defined memory-safety model.
- Standard library, package manager, and stable foreign-function interface.
- CPython interoperability and deployment tooling.
- Complete graph dataflow semantics, text/graph round-tripping, graph debugging, and production visual tooling.
- Fuzzing, security review, performance baselines, and release engineering.

See [ROADMAP.md](ROADMAP.md) for milestone-level progress and the current implementation boundaries.

## Repository structure

| Path | Purpose |
|---|---|
| `compiler/` | Rust compiler implementation |
| `spec/` | Language, type-system, memory, runtime, and IR specifications |
| `docs/` | Guides, tutorials, CLI reference, architecture, and interoperability notes |
| `docs/fa/` | Persian documentation |
| `examples/` | English and Persian source examples and graph samples |
| `visual/` | Graph format, JSON schema, browser editor, and locale catalogs |
| `benchmarks/` | Interpreter benchmark methodology and baseline records |
| `branding/`, `assets/` | Brand guidelines, logos, and project artwork |

## Documentation

- [Documentation index](docs/tutorials/README.md)
- [Compiler build guide](docs/compiler/building.md)
- [CLI reference](docs/usage/cli.md)\n- [Language Server and editor integration](docs/usage/language-server.md)
- [Compiler pipeline](docs/architecture/compiler-pipeline.md)
- [Performance engineering](docs/architecture/performance.md)
- [Language overview](spec/overview.md)
- [Grammar](spec/grammar.md)
- [Type system](spec/type-system.md)
- [Memory model](spec/memory-model.md)
- [Intermediate representation](spec/intermediate-representation.md)
- [Package design](docs/packages.md)
- [Python interoperability design](docs/interop/python.md)
- [Visual programming prototype](visual/README.md)
- [Persian documentation hub](docs/fa/راهنما.md)
- [Persian language specification](docs/fa/زبان-فارسی.md)
- [Persian standard-library design](docs/fa/کتابخانه-پایه.md)
- [Roadmap](ROADMAP.md)
- [Next-generation product and architecture plan](docs/architecture/next-generation-plan.md)

## Design principles

1. **Language parity:** English and Persian are first-class source languages.
2. **One semantic model:** text and visual authoring should converge on the same compiler pipeline.
3. **Verifiable execution:** IR must be validated before optimization or execution.
4. **Honest performance claims:** performance is measured with reproducible workloads.
5. **Explicit memory rules:** safety guarantees must come from enforceable language and compiler rules.
6. **Practical interoperability:** external runtimes and packages must have clear ownership, conversion, and deployment costs.
7. **Specification-led development:** compiler behavior, documentation, and examples must agree.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and open an issue before making substantial language or architecture changes.

## License

Raphoc is distributed under the [Apache License 2.0](LICENSE).
