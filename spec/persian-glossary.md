# Persian technical glossary

This glossary is the authoritative terminology registry for Persian Raphoc. Every public Persian keyword, type name, built-in, standard-library API, compiler command and diagnostic term must be recorded here. Proposed terms are not stable until reviewed and accepted by fluent Persian technical writers.

| Persian term | Technical concept and exact definition | Word-formation rationale / alternatives | Status |
|---|---|---|
| رده | Class: a named reference type declaration | Established Persian word for a category/class; concise and familiar. | Proposed |
| ساختار | Struct: a value-type data structure | Established Persian word meaning structure. | Proposed |
| پیمان | Interface: a behavioral contract | Metaphor of an agreed contract; distinguishes a behavioral interface. | Proposed |
| درست‌نما | Boolean: a value that is true or false | Describes a value with truth status; review for naturalness. | Proposed |
| تهی‌ارجاع | Null reference: an absent object reference | Compound of absence and reference; avoids using the English term. | Proposed |
| گام | Time step / delta time in a frame-based API | Established Persian word for a step or interval. | Proposed |

## Rules for adding terms

1. Use a clear, natural established Persian equivalent when one exists.
2. When no suitable Persian equivalent exists, coin a Persian term; English must not remain the permanent Persian-mode label.
3. Do not use arbitrary English transliteration as a substitute for coining a Persian term.
4. Record the concept, definition, pronunciation when useful, word-formation rationale, alternatives and status.
5. Keep one concept mapped to one accepted term across compiler, editor, standard library, diagnostics and documentation.
6. Obtain review by fluent Persian technical writers before accepting a term.
7. Add compiler/editor tests and Persian examples for every accepted keyword or public API term.
8. Preserve accepted spellings for compatibility; any rename requires a documented migration path.

## Status meanings

- **Proposed:** candidate wording; may change.
- **Reviewed:** linguistic and technical review completed; awaiting language-design acceptance.
- **Accepted:** stable public terminology, backed by tests and documentation.
