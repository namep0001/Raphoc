# Standard library design

The standard library is split into stable, platform-neutral modules and optional capability modules.

## Core modules

- Text and Unicode
- Numeric types and mathematics
- Collections and iteration
- Filesystem and paths
- Environment and process management
- Time and clocks
- Error handling
- Networking and HTTP
- Concurrency and asynchronous tasks
- Serialization and structured data

## Language-localized surfaces

Every public standard-library API has:
- A canonical semantic identity independent of spelling.
- An English name and documentation entry.
- A Persian name and Persian documentation entry.
- Equivalent behavior and type signatures across both source modes.
- Editor completion labels localized to the selected source language.

The Persian surface must not expose English type names or method names. It must use Persian wrappers and names consistently. This requirement applies to examples, diagnostics, templates and generated source.

## Optional modules

Graphics, audio, windowing, GPU compute, database drivers and Python interoperability are optional packages. The core language must not require them.

## Status

This is a design target. The current compiler has no implemented standard library or linker.
