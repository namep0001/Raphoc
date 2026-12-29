# Compiler architecture

## Implemented pipeline

Raphoc currently has two input paths that converge on one compiler pipeline.

```text
UTF-8 source
    |
    v
Unicode-aware lexer
    |
    v
Language-neutral parser
    |
    +-------------------------------+
                                    |
Visual graph JSON                  |
    |                               |
    v                               |
Graph document validation          |
    |                               |
    v                               |
Graph-to-Raphoc source lowering     |
    |                               |
    +----> Unicode-aware lexer <----+
                  |
                  v
          Shared syntax tree
                  |
                  v
          Semantic validation
                  |
                  v
          Initial type checker
                  |
                  v
          Control-flow IR lowering
                  |
                  v
          IR verification
             /       \
            v         v
       Optimizer   Bounded interpreter
            |
            v
       IR verification
```

### Source path

1. **Lexer** — recognizes identifiers, bilingual keywords, literals, comments and symbols. Tokens retain their original lexeme and line/column position.
2. **Parser** — builds a language-neutral syntax tree for the currently supported subset of the class-oriented language.
3. **Semantic validation** — detects duplicate imports, types, members, overload signatures, parameters and selected local declarations; it also checks basic return and loop-control rules.
4. **Type checking** — validates the implemented primitive, array, inheritance, local inference and overload rules.
5. **IR lowering** — converts supported AST constructs into basic blocks, values, instructions and terminators.
6. **IR verification** — checks structural invariants and selected value, call, array and control-flow constraints.
7. **Optimization** — performs conservative constant folding/propagation, branch simplification and unreachable-block pruning, followed by another verification pass.
8. **Interpreter** — executes a bounded subset of verified IR.

### Visual path

The version-1 graph compiler validates node identifiers, supported node kinds, node positions, typed pin directions, connection endpoints, duplicate input connections, execution fan-out, and selected node-specific data. It then generates Raphoc source for the implemented event, call, branch, loop, variable, literal, arithmetic and return subset.

Generated source is passed through the same lexer, parser, semantic validator and type checker as handwritten source. The `graph-ir` command then uses the existing IR lowerer and verifier. This keeps one syntax tree and one execution representation instead of introducing a separate graph runtime.

The initial text-to-graph exporter supports a single top-level parameterless `void` function with top-level variables, assignments, calls, `if`/`else`, `while` and void returns. It rejects classes, multiple functions, parameters, `for`, `break`, `continue`, nested local declarations and non-void returns.

The visual graph compiler is an initial implementation. Shared execution tails, data-dependent cycles, loop conditions containing value-returning call nodes, text-to-graph conversion, full graph dataflow semantics and graph debugging remain unfinished.

## Command-line entry points

- `source-to-graph` — convert the supported text-source subset into version-1 graph JSON.
- `graph-source` — validate a graph and print generated source.
- `graph` — lower a graph through the shared parser and checks, then print its AST.
- `graph-ir` — lower a graph into IR and verify it.
- `graph-opt` — optimize graph-generated IR and verify the optimized module again.
- `parse`, `check`, `ir`, `opt`, `run` and `bench` — operate on text source.

See the [CLI guide](../usage/cli.md) for examples and current limitations.

## Compiler implementation and self-hosting direction

The current Rust compiler is the initial bootstrap implementation. It must remain an implementation detail rather than defining Raphoc's language semantics. Once the language, runtime, standard library and native compilation path are complete enough, compiler subsystems will be ported to Raphoc incrementally. The self-hosted compiler must ultimately compile Raphoc programs and rebuild itself, with reproducible bootstrap checks. Rust may be used during bootstrap and testing, but it must not remain a mandatory dependency of the final Raphoc compiler toolchain.

## Architectural constraints

- The parser preserves original source spans and spelling.
- Persian and English spellings must produce equivalent semantic nodes.
- Visual graphs converge on the same parser, semantic model and IR; they do not define a second execution model.
- The language specification remains independent of LLVM implementation details.
- Python support will be an explicit interoperability bridge. It will not silently compile arbitrary Python modules into native Raphoc code.
- Runtime services must be opt-in or clearly declared in build metadata.

## Not implemented yet

- Complete grammar, module/package resolution and complete static type-system soundness.
- Fully typed IR and complete instruction/call/control-flow type verification.
- Complete runtime semantics, native code generation, linking and executable/library output.
- Ownership, borrowing and lifetime analysis.
- Standard library, package manager and stable foreign-function interface.
- CPython interoperability.
- Production visual editor, complete graph semantics, graph debugging and text/graph round-tripping.

Raphoc remains an early-development compiler project. The current IR interpreter and visual graph compiler each support defined subsets; neither establishes production readiness.
