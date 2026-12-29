# Contributing to Raphoc

Thank you for considering a contribution. By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md). Security issues must be reported through the process in [SECURITY.md](SECURITY.md), not in public issues.

## Before changing the language

- Read `spec/overview.md` and `spec/persian-language.md`.
- Open an issue for grammar, type-system, runtime or standard-library changes.
- Include examples in both English and Persian when a change affects source syntax.
- Keep the language specification, compiler and tests in sync.

## Engineering expectations

- Prefer small, reviewable changes.
- Add regression tests for lexer, parser, type checker and code generation behavior.
- Never describe a planned feature as implemented.
- Avoid silent source rewriting. Diagnostics must identify the original source location.
- Preserve Unicode source text and meaningful Persian right-to-left display.
- Do not normalize user identifiers in a way that changes their identity unexpectedly.

## Persian-first terminology and authoring

Persian source mode must be a complete first-class programming experience. A user must be able to write, read, build, debug and document a program without needing English keywords, type names, standard-library identifiers, compiler commands or diagnostics.

- Use established, natural Persian terminology when it expresses the concept clearly.
- When no clear and natural Persian equivalent exists, coin a Persian term. Do not leave the English technical term as the permanent user-facing substitute.
- Coined terms must be pronounceable, concise, consistent with Persian word formation where practical, unambiguous in the language, and reviewed for clarity.
- Record every term in `spec/persian-glossary.md` with its concept, definition, spelling, rationale, and status (proposed or accepted).
- Use accepted terms consistently across syntax, built-ins, standard library, diagnostics, CLI, visual editor, tutorials and reference documentation.
- Add lexer/parser/type-checker/editor tests for new Persian terms and verify right-to-left rendering.
- Keep English source as a parallel authoring mode that maps to the same semantics. Do not make Persian syntax a mechanical transliteration of English syntax.

## Reporting bugs

Include the compiler version, operating system, exact command, smallest reproducing source file, expected behavior and actual behavior.
