# Compiler architecture

## Current implementation

The Rust workspace currently contains these front-end and execution stages:

1. **Lexer** — recognizes identifiers, bilingual keywords, literals, comments and symbols. Tokens retain their original lexeme and line/column position.
2. **Parser** — builds a language-neutral syntax tree for a small subset of class-oriented programs.
3. **Semantic checks** — detects duplicate imports, classes, class members, parameters and selected local declarations; it also checks basic return-value rules.
4. **Type checking** — validates the currently implemented primitive, array, inheritance and overload rules.
5. **IR lowering and verification** — lowers the supported AST subset to control-flow IR and verifies structural and selected type invariants.
6. **Interpreter** — executes a bounded subset of verified IR.
7. **Visual graph lowering** — validates version-1 JSON graph documents, generates equivalent source for the supported graph subset, and sends it through the same parser, semantic checks, type checker and IR pipeline.

The command-line program exposes `normalize`, `tokens`, `parse`, `check`, `run`, `ir`, `opt`, `bench`, `graph-source`, `graph` and `graph-ir`.

## Planned full pipeline

```text
UTF-8 source ---------------- visual graph JSON
          |                         |
          v                         v
Unicode-aware lexer       Graph validation + source lowering
          |                         |
          +------------+------------+
                       |
                       v
              Unicode-aware lexer
          |
          v
Language-neutral parser / graph lowering
          |
          v
Name resolution and type checking
          |
          v
Ownership and lifetime analysis
          |
          v
Typed intermediate representation
          |
          v
Optimization pipeline
          |
          v
LLVM native code generation
          |
          v
Linker + selected runtime services
          |
          v
Native executable or library
```

## Important boundaries

- The parser must preserve original source spans and spelling.
- Persian and English spellings must produce equivalent semantic nodes.
- Visual graphs must lower into the same intermediate representation; they must not invent a separate execution model.
- The language specification must remain independent of LLVM implementation details.
- Python support will be an explicit interoperability bridge. It will not silently compile arbitrary Python modules into native Raphoc code.
- Runtime services must be opt-in or clearly declared in build metadata.

## Not implemented yet

There is no complete type checker, ownership checker, intermediate representation, LLVM integration, linker driver, package manager, Python bridge or visual editor. The current front end is a foundation for those components, not a finished compiler.
