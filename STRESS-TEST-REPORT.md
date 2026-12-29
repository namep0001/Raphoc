# Raphoc Stress Test Report

**Result: PASS — 7 of 7 stress workloads completed successfully.**

- Tested commit: `6c0a940c119567c0c249e75220f0d9685edc9efb`
- CI run: https://github.com/namep0001/Raphoc/actions/runs/52539706159
- Environment: GitHub-hosted Ubuntu 26.04, Linux x86_64
- Rust: `rustc 1.101.0 (4fe83d837 2026-12-22)`
- Python: 3.14.4
- Per-command timeout: 180 seconds

## Stress workloads

| Workload | Wall time | Result |
|---|---:|---|
| 1,500 declarations: lexing, parsing, type checking and IR verification | 0.005 s | PASS |
| 1,500 declarations: end-to-end execution | 0.006 s | PASS |
| 40,000-iteration loop with 64-bit accumulator | 0.024 s | PASS |
| Execution-step budget exhaustion and controlled termination | 0.040 s | PASS |
| Unbounded recursion and controlled depth-limit termination | 0.001 s | PASS |
| 10,000 interpreter invocations: `examples/run-en.raphoc` | 0.358 s | PASS |
| 10,000 interpreter invocations: `examples/benchmark-arrays.raphoc` | 0.478 s | PASS |

## Interpreter benchmark distribution

Each benchmark command performs 10 warm-up runs followed by 5 measured samples of 10,000 fresh interpreter invocations. The values below are nanoseconds per interpreter invocation.

| Program | Minimum | Median | Maximum |
|---|---:|---:|---:|
| `examples/run-en.raphoc` | 6,924 ns | 7,211 ns | 7,270 ns |
| `examples/benchmark-arrays.raphoc` | 9,482 ns | 9,536 ns | 9,572 ns |

These measurements describe this GitHub-hosted runner and commit. They are not a cross-machine performance guarantee.

## Full CI verification

The same run also passed:
- Rust workspace tests
- English and Persian example validation
- Persian hello-world execution
- Visual editor JavaScript syntax check
- Graph schema and locale JSON validation
- Release build
- Existing interpreter benchmarks
- Stress suite and report publication

## Resource-limit observation

The first 100,000-iteration sustained-loop attempt exceeded the interpreter's configured one-million-step budget and was terminated with the expected runtime error. The sustained workload was calibrated to 40,000 iterations, which completed successfully. A separate 300,000-iteration workload verifies that the VM rejects over-budget execution cleanly. The runtime limit itself was not raised.

## Reproduction

From the repository root, build the release compiler and run:

```sh
cargo build --workspace --release
python3 scripts/stress-test.py
```

The CI workflow runs this suite on pushes to `main` and publishes `stress-results.md` as the `raphoc-stress-test-report` artifact for 90 days.
