# Raphoc

<p align="center">
  <img src="assets/brand/raphoc-mark.svg" width="112" alt="Raphoc mark">
</p>

<h1 align="center">Raphoc</h1>
<p align="center"><strong>One language. Three ways to create.</strong></p>

<p align="center"><a href="https://github.com/namep0001/Raphoc/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/namep0001/Raphoc/actions/workflows/ci.yml/badge.svg?branch=development%2Fraphoc-language-foundation"></a> <img alt="License" src="https://img.shields.io/badge/license-Apache--2.0-blue.svg"></p>
<p align="center">A planned native, multilingual and visual programming language.</p>

Raphoc is an ambitious general-purpose language project designed around three equally important authoring modes:

- **English source** with a clean, Unity-inspired class and component style.
- **Persian source** with a genuinely Persian vocabulary, standard-library surface and right-to-left editor experience.
- **Visual programs** built from typed nodes and represented by the same language model.

The compiler currently includes a bounded interpreter for a useful subset of verified intermediate code. The long-term compiler direction is native code generation, explicit and predictable memory management, and optional runtime services. Python interoperability is planned as an integration layer so existing Python packages can be used where practical.

> **Project status: early development.** This repository currently contains a bilingual compiler front end, initial static checks, overload resolution, a verified control-flow IR, and an interpreter for a defined subset of that IR. The interpreter supports scalar operations, functions, branches, loops, arrays and console output, with bounded execution. It is not a native compiler and does not yet implement all language features. Native code generation, complete type checking, ownership and memory safety, package support, and Python interoperability remain roadmap work. A first browser-based visual editor prototype exists, but it cannot execute graphs or generate Raphoc code yet.

## A first look

English:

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

Persian:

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

Persian mode has its own vocabulary and standard-library surface. It does not require English keywords, English type names or English API names. The compiler maps both source vocabularies to the same language-neutral syntax model while retaining original source spelling for diagnostics and tools.

Array declarations, nested arrays, indexing, contextual empty literals and mutable-array invariance are covered by the current checker. See the [array tutorial](docs/tutorials/arrays.md), its [Persian counterpart](docs/fa/آرایه‌ها.md), and the validated [English](examples/arrays-en.raphoc) and [Persian](examples/arrays-fa.raphoc) examples.

## Repository map

- `compiler/` — compiler implementation.
- `spec/` — normative language design, including the initial [intermediate representation](spec/intermediate-representation.md).
- `docs/` — guides, tutorials, compiler usage, package design and reference material.
- `examples/` — example programs.
- `visual/` — visual graph format, editor prototype and localized node labels.
- `benchmarks/` — reproducible interpreter benchmark methodology and CI baseline records.
- `branding/` and `assets/` — identity, logo and project artwork.

## Getting started

Build and run the current Persian hello-world sample with `cargo run -p raphoc-compiler -- run examples/hello-fa.raphoc`. The interpreter currently requires exactly one zero-argument entry named `main`, `Main`, or `آغاز`. See the [CLI guide] for supported runtime features and limitations. The compiler is under active construction. See [the compiler guide](docs/compiler/building.md), [CLI guide](docs/usage/cli.md), [package design](docs/packages.md), [visual editor prototype](visual/editor/index.html), [Persian documentation hub](docs/fa/راهنما.md), [Persian beginner tutorial](docs/fa/آموزش-نخست.md), [array tutorial](docs/tutorials/arrays.md), [Persian language specification](docs/fa/زبان-فارسی.md), [Persian standard-library design](docs/fa/کتابخانه-پایه.md), and [roadmap](ROADMAP.md).

## Design principles

1. Native performance must be measured, not advertised without benchmarks.
2. Memory safety must be enforced by compiler rules, not marketing claims.
3. English and Persian are first-class source languages.
4. Persian mode must not require English keywords or English standard-library names.
5. Visual graphs and text source must share one semantic model.
6. Python interoperability must be explicit about runtime and packaging costs.
7. The language specification is the contract; examples and compiler behavior must follow it.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md), then open an issue before proposing a major language change.

## License

Apache-2.0. See [LICENSE](LICENSE).
