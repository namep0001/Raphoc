#!/usr/bin/env python3
"""Deterministic compiler/interpreter stress suite for Raphoc."""
from __future__ import annotations
import os, platform, re, subprocess, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target" / "release" / ("raphoc.exe" if os.name == "nt" else "raphoc")
TIMEOUT = 180

def run(args, expected=None, must_fail=False):
    start = time.perf_counter()
    result = subprocess.run([str(BIN), *args], cwd=ROOT, text=True, capture_output=True, timeout=TIMEOUT)
    elapsed = time.perf_counter() - start
    output = result.stdout.strip() + "\n" + result.stderr.strip()
    if must_fail:
        if result.returncode == 0:
            raise AssertionError(f"Expected failure for {args}, command succeeded")
    elif result.returncode != 0:
        raise AssertionError(f"Command failed: {args}\n{result.stderr}")
    if expected is not None and result.stdout.strip() != expected:
        raise AssertionError(f"Unexpected output for {args}: {result.stdout.strip()!r}, expected {expected!r}")
    return output.strip(), elapsed

def main():
    if not BIN.is_file():
        raise SystemExit(f"Release compiler not found: {BIN}")
    records = []
    with tempfile.TemporaryDirectory(prefix="raphoc-stress-") as tmp:
        tmp_path = Path(tmp)
        declarations = "\n".join(f"int stress_function_{n}() {{ return {n}; }}" for n in range(1500))
        source = tmp_path / "declarations.raphoc"
        source.write_text(declarations + "\nvoid main() { Print(stress_function_1499()); }\n", encoding="utf-8")
        _, elapsed = run(["check", str(source)])
        records.append(("1,500 declarations: lex + parse + typecheck + IR verification", elapsed, "PASS", ""))
        _, elapsed = run(["run", str(source)], expected="1499")
        records.append(("1,500 declarations: end-to-end execution", elapsed, "PASS", ""))

        sustained = tmp_path / "sustained.raphoc"
        sustained.write_text("void main() { int i = 0; int total = 0; while (i < 40000) { total += i; i += 1; } Print(total); }\n", encoding="utf-8")
        _, elapsed = run(["run", str(sustained)], expected="799980000")
        records.append(("40,000-iteration loop / 64-bit accumulator", elapsed, "PASS", ""))

        bounded = tmp_path / "step-limit.raphoc"
        bounded.write_text("void main() { int i = 0; while (i < 300000) { i += 1; } }\n", encoding="utf-8")
        output, elapsed = run(["run", str(bounded)], must_fail=True)
        if "گام" not in output and "step" not in output.lower():
            raise AssertionError(f"Step-limit failure did not report the execution budget: {output!r}")
        records.append(("Execution budget exhaustion / controlled termination", elapsed, "PASS", ""))

        recursion = tmp_path / "recursion-limit.raphoc"
        recursion.write_text("int recurse(int n) { return recurse(n + 1); } void main() { Print(recurse(0)); }\n", encoding="utf-8")
        output, elapsed = run(["run", str(recursion)], must_fail=True)
        if "عمق" not in output and "depth" not in output.lower() and "بازگشت" not in output:
            raise AssertionError(f"Recursion-limit failure was not diagnosed: {output!r}")
        records.append(("Unbounded recursion / controlled depth-limit termination", elapsed, "PASS", ""))

        for fixture in ("examples/run-en.raphoc", "examples/benchmark-arrays.raphoc"):
            output, elapsed = run(["bench", fixture, "10000"])
            if "median_ns_per_run," not in output or "min_ns_per_run," not in output:
                raise AssertionError(f"Benchmark output malformed for {fixture}: {output}")
            median = re.search(r"^median_ns_per_run,(\\d+)$", output, re.MULTILINE)
            minimum = re.search(r"^min_ns_per_run,(\\d+)$", output, re.MULTILINE)
            maximum = re.search(r"^max_ns_per_run,(\\d+)$", output, re.MULTILINE)
            if not (median and minimum and maximum):
                raise AssertionError(f"Benchmark metrics missing for {fixture}: {output}")
            detail = f"min {minimum.group(1)} / median {median.group(1)} / max {maximum.group(1)} ns"
            records.append((f"10,000-run benchmark: {fixture}", elapsed, "PASS", detail))

    lines = [
        "# Raphoc stress-test report", "",
        f"- Commit: {os.environ.get('GITHUB_SHA', 'local')}",
        f"- Platform: {platform.platform()}",
        f"- Python: {platform.python_version()}",
        f"- Compiler: {subprocess.check_output(['rustc', '--version'], text=True).strip()}",
        f"- Workload timeout: {TIMEOUT}s per command", "",
        "| Workload | Wall time (s) | Result | Interpreter ns/run (min / median / max) |", "|---|---:|---|---|",
    ]
    lines.extend(f"| {name} | {elapsed:.3f} | {status} | {detail} |" for name, elapsed, status, detail in records)
    lines += ["", f"Result: {len(records)}/{len(records)} workloads passed.", ""]
    report = "\n".join(lines)
    (ROOT / "stress-results.md").write_text(report, encoding="utf-8")
    print(report)

if __name__ == "__main__":
    main()
