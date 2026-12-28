# Raphoc benchmark records

The CI pipeline runs the interpreter benchmark in the optimized Rust release profile against `examples/run-en.raphoc`.

Each recorded sample uses:
- 10 warm-up interpreter invocations.
- 5 measured samples.
- 1,000 invocations per sample.
- Minimum, median and maximum nanoseconds per invocation.
- A fresh interpreter instance per invocation.
- Parsing, type checking, IR lowering and verification excluded from the timed region.
- Interpreter setup and execution included in the timed region.

CI also prints the Rust compiler version, runner kernel, and CPU model beside the measurement. Results are specific to that runner and commit; they are not a cross-platform performance claim and should not be compared with measurements from different runner classes.

The baseline CSV is updated only from a completed CI run. No locally estimated or fabricated figures belong here.
