# Raphoc performance engineering

## Objective

Raphoc targets competitive native-code performance while retaining a productive language, a precise type system, and first-class English and Persian source modes. Performance claims must be supported by reproducible measurements. The project does not claim to outperform Rust until comparable native workloads demonstrate that result.

## Performance layers

1. **Compiler throughput:** measure lexing, parsing, name resolution, type checking, IR construction, optimization, and code generation separately.
2. **Runtime throughput:** measure representative CPU, allocation, collection, string, I/O, and concurrency workloads.
3. **Generated-code quality:** inspect optimization behavior, code size, inlining, bounds-check elimination, vectorization, and register pressure.
4. **Startup and memory:** measure process startup, peak resident memory, allocation volume, and executable size.
5. **Developer iteration:** measure incremental build and diagnostic latency.

## Backend strategy

The first production native backend should use LLVM rather than treating the current interpreter as the final execution engine. Raphoc's front end and typed IR remain language-owned; LLVM is a code-generation and optimization dependency. The compiler must preserve Raphoc's specified overflow, floating-point, memory, and safety semantics when selecting LLVM optimization flags.

A later optimizer may add profile-guided optimization, link-time optimization, specialization, and target-specific tuning where benchmarks justify their cost. These are opt-in or policy-controlled until their build-time and binary-size trade-offs are understood.

## Runtime performance rules

- Keep dynamic dispatch out of statically resolved call paths.
- Represent primitive values without heap allocation.
- Use contiguous storage for arrays and other sequential collections.
- Make bounds checks removable only when the compiler can prove safety.
- Avoid unnecessary reference counting and cloning in hot paths.
- Keep allocation and ownership rules explicit in the language specification.
- Use monomorphization or specialization only where code-size growth is controlled.
- Keep debug and safety instrumentation available independently of release optimization.

## Benchmark policy

Every benchmark must record the source revision, compiler version, target triple, CPU, operating system, build flags, workload, warm-up policy, sample count, and measured statistic. Compare Raphoc and Rust implementations of the same algorithm, using equivalent data structures, safety requirements, input sizes, and optimization settings. Publish source code and raw results.

Never compare the current IR interpreter with optimized Rust native code and call the result a language-speed comparison. Interpreter measurements are useful for interpreter engineering only.

The benchmark suite must include:

- Integer and floating-point arithmetic.
- Branch-heavy and loop-heavy workloads.
- Function calls and recursion.
- Arrays, strings, and collection traversal.
- Allocation-heavy object workloads.
- File and network I/O.
- Parallel workloads and synchronization.
- Compile-time throughput, peak memory, startup, and binary size.

Report median and dispersion across repeated runs. Keep machine-specific baselines separate. Performance regressions should be investigated rather than hidden by changing workloads or runner classes.

## Release gates

A performance claim is accepted only when:

1. The benchmark is reproducible from a documented command.
2. The compared implementations have equivalent semantics and workloads.
3. Both implementations use documented release configurations.
4. Results include multiple runs and machine details.
5. Correctness tests pass independently of benchmark results.
6. The claim states the workload and target platform rather than implying universal superiority.

Raphoc 1.0 requires a stable native backend and a published baseline suite. Beating Rust across all workloads is not a 1.0 gate; it is a long-term research target that must be earned workload by workload.
