# Raphoc Development Rules

## Complete-system progress rule

Development must advance Raphoc as a complete programming language and toolchain. Do not treat isolated helper functions, individual operators, or tiny verifier checks as standalone milestones.

When continuing development, work toward an integrated, usable capability across every affected layer. For a language feature, inspect and update the relevant specification, lexer/parser, semantic analysis and type checking, IR lowering and verification, interpreter or native backend, standard library, diagnostics, examples, tests, and documentation as applicable. Do not add layers that are not relevant to the feature, and do not claim support in a layer that is not implemented.

A milestone is complete only when:
- The user-facing language behavior is specified and coherent.
- The implementation is integrated through all currently applicable compiler/runtime paths.
- Positive, negative, and regression tests cover the behavior.
- Diagnostics identify actionable source locations where applicable.
- English and Persian authoring remain semantically equivalent where the feature is exposed in both.
- Examples and user documentation explain the usable feature and its current limits.
- CI or the strongest available project verification has passed.

Work in coherent, dependency-ordered batches. Prefer completing a vertical slice over accumulating disconnected patches. Track unfinished work explicitly in the roadmap. Do not inflate progress by splitting one feature into a sequence of trivial commits or by reporting a small internal change as a project milestone.

## Accuracy and delivery

- Distinguish implemented, experimental, and planned capabilities in code, documentation, and release notes.
- Never claim local tests, CI success, native performance, or runtime support without direct verification.
- Before changing an existing design, inspect its callers, tests, specifications, and downstream dependencies.
- Preserve existing behavior unless a change is required by the design; add regression coverage for intentional changes.
- Keep commits focused on coherent, reviewable units of work, while ensuring the overall milestone is integrated.
