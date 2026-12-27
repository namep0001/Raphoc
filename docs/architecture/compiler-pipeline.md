# Compiler architecture

## Current implementation

The Rust workspace currently contains three front-end stages:

1. **Lexer** — recognizes identifiers, bilingual keywords, literals, comments and symbols. Tokens retain their original lexeme and line/column position.
2. **Parser** — builds a language-neutral syntax tree for a small subset of class-oriented programs.
3. **Semantic checks** — detects duplicate imports, classes, class members, parameters and selected local declarations; it also checks basic return-value rules.

The command-line program exposes `normalize`, `tokens`, `parse` and `check`.

## Planned full pipeline

```text
UTF-8 source / visual graph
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
