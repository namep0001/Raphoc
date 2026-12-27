# Raphoc memory model proposal

## Goals

Raphoc targets native performance with memory safety enforced before code generation. The intended default is deterministic ownership and borrowing, with optional shared ownership for cases where a value genuinely needs multiple owners.

This document is a design proposal. The compiler does not yet implement ownership or lifetime checking.

## Value categories

- **Value data**: small values copied directly, such as integers, floating-point values and simple structures.
- **Owned data**: heap-backed values with one clear owner. Ownership transfer is explicit in the type system.
- **Borrowed references**: temporary access to an owned value without transferring ownership.
- **Shared references**: immutable references that may be copied safely.
- **Shared mutable data**: available only through explicit synchronization or a controlled shared-ownership abstraction.

## Borrowing rules

The proposed rules follow an ownership-and-borrowing model:

1. Each owned value has one active owner.
2. Ownership may move to another variable or function.
3. Many immutable borrows may coexist.
4. A mutable borrow is exclusive for its lifetime.
5. A value cannot be destroyed while a borrow is live.
6. References cannot outlive the value they refer to.
7. Mutable access across threads requires synchronization.

The compiler must report violations before native code generation.

## Shared ownership

Reference-counted shared ownership is an optional library facility. It is not the default for every object. Cycles must be handled through weak references or explicit cycle-breaking patterns.

A tracing garbage collector is not part of the default runtime. A future optional managed runtime may provide one only for explicitly selected application domains.

## Unsafe operations

Unsafe code is isolated in explicit blocks or modules. It may be used for foreign-function interfaces, low-level memory access, device APIs and carefully reviewed performance primitives. Unsafe code must not silently disable checks outside its declared boundary.

## Runtime design

Ordinary native programs should not require a garbage collector or managed virtual machine. Optional services such as Python interoperability may bring their own runtime dependencies and must be declared in project metadata.

## Status

No ownership checker, borrow checker, lifetime inference, shared-reference runtime or unsafe boundary enforcement is implemented yet.
