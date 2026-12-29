# Raphoc compiler self-hosting plan

## Objective

Raphoc will ultimately compile Raphoc. The compiler written in Raphoc must be a real implementation of the language, capable of compiling ordinary projects and rebuilding itself. Rust is the current implementation language for the bootstrap compiler, not a permanent language or runtime dependency.

## Required order

Self-hosting begins only after the language has a stable specification, a sufficiently complete type system, runtime, standard library and native compilation path. Do not start a superficial rewrite while essential language features are still missing.

1. Complete and freeze the Raphoc 1.0 language specification and conformance suite.
2. Complete the standard library, runtime primitives, file/process access and data structures needed by compiler software.
3. Ensure the bootstrap compiler can compile the full Raphoc subset required for compiler development.
4. Port compiler foundations into Raphoc: diagnostics, source files/spans, tokens, lexer and parser.
5. Port semantic analysis: symbol tables, module resolution, type checking and diagnostics.
6. Port typed IR, verification, optimization and lowering.
7. Port native backend orchestration, linker integration and compiler CLI.
8. Build the Raphoc compiler with the Rust bootstrap compiler.
9. Use that compiler to rebuild the compiler, then rebuild again and compare outputs or documented normalized artifacts.
10. Validate the self-hosted compiler against the complete conformance, regression, stress, security and cross-platform suites.
11. Make the self-hosted toolchain the normal release path. Retain the bootstrap compiler only as a documented recovery/bootstrap mechanism if needed.

## Independence requirements

- The normative language specification must not derive its rules from Rust.
- The self-hosted compiler must use Raphoc syntax, types, libraries and runtime semantics.
- Do not expose Rust types, macros, ownership rules, panic behavior or package conventions as Raphoc language features by accident.
- Backend use of LLVM or other code-generation infrastructure is an implementation choice; it must not leak into source-language semantics.
- The final compiler distribution must not require users to install Rust.
- Any temporary or retained Rust bootstrap dependency must be explicitly documented and tested.

## Bootstrap acceptance criteria

- The compiler builds from a clean checkout using documented steps.
- The compiler compiles the complete supported Raphoc compiler source tree.
- A compiler built by the bootstrap compiler can rebuild that same source tree.
- Repeated bootstrap stages produce equivalent outputs under a documented reproducibility policy.
- The self-hosted compiler passes the same conformance and regression tests as the bootstrap compiler.
- The release toolchain works without a Rust installation.
- Build logs, compiler versions, artifact hashes and test results are published for release candidates.

## Non-goals

- Rewriting the compiler before Raphoc can express the compiler reliably.
- Translating Rust source line-by-line and calling the result self-hosting.
- Defining Raphoc semantics by copying Rust behavior.
- Claiming self-hosting merely because a small Raphoc program can compile another small program.
