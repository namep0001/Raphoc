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

## Persian terminology

Persian source mode must use Persian keywords and Persian standard-library names. New technical terms should be coined only when no clear, natural Persian equivalent exists. Record each coined term, its definition and its linguistic rationale in `spec/persian-glossary.md`.

## Reporting bugs

Include the compiler version, operating system, exact command, smallest reproducing source file, expected behavior and actual behavior.
