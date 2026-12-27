# Python interoperability

## What the planned bridge provides

The planned bridge will let a Raphoc application call selected Python modules through CPython. This is intended to make established scientific, machine-learning, image-processing and automation packages available without rewriting them.

The bridge does not turn Python source into native Raphoc code. Native Raphoc code and Python code have different execution and memory models.

## Planned workflow

1. Enable Python interoperability in the project manifest.
2. Select a supported CPython version.
3. Declare and lock Python package versions.
4. Import a Raphoc binding package.
5. Convert values explicitly at the boundary.
6. Handle bridge errors and Python exceptions.

## Persian source

Persian projects will use Persian facade packages. A Persian source file must not need to write package names such as NumPy, Pandas or PyTorch directly. The package manifest and facade map those names to the selected external packages.

## Current status

The bridge is not implemented. See [the interoperability specification](../../spec/python-interop.md) for its proposed ABI, ownership, packaging and security rules.
