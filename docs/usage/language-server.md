# Raphoc Language Server

The compiler includes an initial Language Server Protocol (LSP) implementation. It runs as a child process over standard input/output using LSP Content-Length framing.

## Start the server

```sh
cargo build --release -p raphoc-compiler
target/release/raphoc lsp
```

On Windows, use `target\\release\\raphoc.exe lsp`. The server writes protocol messages to standard output; do not mix logs into that stream.

## Implemented editor capabilities

- Bilingual English/Persian keyword completion.
- Completion for identifiers found in the open document.
- Built-in output function suggestions (`print` and `چاپ`).
- Completion edits replace the typed prefix.
- Live diagnostics from the existing lexer, parser, semantic validator and type checker.
- Hover descriptions for language keywords and built-in output functions.
- Basic function signature help, including active-parameter tracking.
- Full-document synchronization and UTF-16 LSP position handling.

## Current limitations

This is the first protocol foundation, not a complete IDE integration. The current server does not yet provide member completion after `.`, imported-module or standard-library symbol indexing, overload-aware signature selection, semantic token highlighting, rename, go-to-definition, references, code actions/quick fixes, automatic imports, or source formatting. Signature help uses declarations visible in the current document and is intentionally basic. Completion indexes identifiers lexed from the current open document; it does not yet perform full scope-aware name resolution.

The server currently uses full-document synchronization. Incremental text edits and workspace-wide indexing are future work.

## Editor integration

Any editor with a configurable stdio LSP client can launch `raphoc lsp`. Associate `.raphoc` files with the Raphoc language server and pass the `lsp` argument to the compiler executable.

For a local development build, use `target/debug/raphoc` on Linux/macOS or `target/debug/raphoc.exe` on Windows.

The compiler is still evolving; editor behavior follows the supported compiler grammar and type-checking subset.
