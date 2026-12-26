# Raphoc packages and project manifests

## Project manifest

A Raphoc project will use a root `raphoc.toml` manifest. The manifest records project identity, language edition, source language, entry file, compilation target, optimization profile and dependencies.

The source language setting is a default for editor templates, diagnostics and generated examples. Individual source files may declare their own language mode when a project uses mixed English and Persian source.

## Example

See [the sample project manifest](../examples/project/raphoc.toml) and its [Persian entry file](../examples/project/src/برنامه.raphoc).

## Planned package manager

The package manager will provide:
- A central package registry and optional private registries.
- Semantic version requirements and deterministic lockfiles.
- Dependency graph resolution and checksum verification.
- Platform and target-specific packages.
- Native library and system dependency declarations.
- Python environment and wheel resolution when Python interoperability is enabled.
- License metadata and dependency notices.
- Offline cache and reproducible builds.

## Planned commands

```sh
raphoc init
raphoc add <package>
raphoc remove <package>
raphoc restore
raphoc update
raphoc build
raphoc run
raphoc test
raphoc publish
```

These commands describe the intended interface. They are not implemented by the current compiler prototype.

## Status

There is no package resolver, registry client, lockfile implementation or build orchestrator yet.
