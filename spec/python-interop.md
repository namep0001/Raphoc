# Python interoperability specification

## Goal

Raphoc will provide an explicit bridge to the CPython runtime so projects can reuse Python packages where their dependencies and licenses permit. Python code remains Python code executed by CPython; it is not silently translated into native Raphoc machine code.

## Proposed architecture

- The native Raphoc executable links to or loads a compatible CPython runtime only when Python interoperability is enabled.
- A project declares the Python runtime requirement and package environment in its manifest.
- Raphoc values cross the bridge through explicit conversion rules.
- Python objects are represented by opaque managed handles. Their lifetime is tied to a bridge-owned reference and released deterministically.
- Calls acquire the CPython global interpreter lock when required by the selected CPython build.
- Python exceptions are converted into structured Raphoc interop errors while retaining the original exception type and traceback for diagnostics.

## Source-language surface

English projects may import Python modules through an explicit interop namespace. Persian projects must use Persian facade packages and Persian aliases. Raw English package identifiers must not leak into Persian source.

Illustrative English syntax (not implemented):

```raphoc
using Python.NumPy;

public class Analysis
{
    void Start()
    {
        var values = Python.NumPy.Array([1, 2, 3]);
    }
}
```

Illustrative Persian facade syntax (not implemented):

```raphoc
استفاده از رافوک.پایتون.آرایه;

همگانی رده تحلیل
{
    تهی آغاز()
    {
        متغیرها داده‌ها = آرایه.بساز([۱، ۲، ۳]);
    }
}
```

The Persian facade maps to the selected Python package binding in the project manifest. The Persian program does not need to spell the external package's English name.

## Conversion policy

| Raphoc value | Python representation |
|---|---|
| Boolean | `bool` |
| Integer | `int` |
| Floating-point | `float` |
| Text | `str` |
| Byte buffer | `bytes` or `memoryview` |
| Sequence | list-like bridge wrapper |
| Map | dict-like bridge wrapper |
| Native Raphoc object | opaque proxy unless an explicit binding exists |

Large arrays and tensors should support zero-copy or shared-buffer exchange when layout, mutability, alignment and lifetime requirements match. A zero-copy path must never be assumed without validation.

## Performance boundaries

Native Raphoc code remains native. A call into Python incurs a boundary cost and executes under Python runtime rules. Performance-critical loops should remain in Raphoc or use native extensions such as NumPy and PyTorch kernels.

## Packaging and deployment

The package manager must record:
- CPython version and ABI compatibility.
- Required Python packages and pinned versions.
- Platform-specific wheels or native dependencies.
- Whether the application bundles Python or requires a system runtime.
- License metadata and transitive dependency notices.

## Security

Python packages execute with the permissions of the host application. The bridge is not a sandbox. Projects must be able to disable Python interoperability and inspect the resolved dependency set.

## Status

This is a design specification only. No CPython embedding, package resolver, value conversion or Persian facade packages are implemented yet.
