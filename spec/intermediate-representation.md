# Intermediate representation

## Status

Raphoc has an initial control-flow intermediate representation (IR), an AST lowering pass, a structural verifier, and a conservative constant optimizer. This is a compiler-internal prototype. It is not LLVM IR, machine code, bytecode, or an executable format. There is no register allocator, runtime ABI, or backend yet.

## Function model

The current IR module contains top-level functions, class methods, and constructors. Methods use a qualified display name such as `Player::Move`; constructors use `Player::new`. Function parameters and return types are retained as source-level names.

Each function contains numbered basic blocks. Block zero is the entry block. A block contains an ordered instruction sequence and a terminator.

## Values and instructions

Instructions produce monotonically numbered temporary values where a result is needed. The current instruction set covers:

- Constants, local loads and stores, and the current instance.
- Unary and binary operations.
- Object construction, field reads and writes.
- Direct and indirect calls.
- Array construction, indexed reads and writes.

Assignment lowering evaluates the destination before the right-hand side and evaluates a compound-assignment destination only once.

## Control flow

Terminators currently include:

- `Return`
- `Jump`
- `Branch` with a condition and two destination blocks
- `Unreachable`

The lowering pass creates basic blocks for `if/else`, `while`, and counted `for` loops. A loop-target stack routes `break` to the loop exit and `continue` to the condition or increment block as appropriate. Branches whose two arms terminate produce an unreachable merge block.

## Structural verification

Before printing IR, the compiler verifies:

- Unique basic-block IDs and a valid entry block.
- Existing branch and jump targets and a terminator for every block.
- Unique temporary-value definitions and valid value references.
- Definition order within a block and dominance for values used across reachable blocks.
- Function return contracts: void functions cannot return values, non-void functions must return one.
- Unique parameter names within each function.

The verifier is structural and only checks the return-value presence contract.

## Optimization

The current conservative optimizer:

- Folds supported constant unary and binary expressions.
- Propagates constants across basic blocks for immutable temporary values.
- Replaces branches with known Boolean conditions by direct jumps.
- Removes blocks unreachable from the function entry and renumbers the remaining control-flow graph.

Cross-block propagation relies on the IR verifier's dominance rule: a value definition must dominate every reachable use. The optimizer does not propagate mutable local-variable contents through `Load`/`Store`, perform general dead-code elimination, or schedule instructions. It also does not yet validate returned-value types, operand types, call signatures, or instruction-specific type constraints.

## Current limitations

- The IR is not typed or in SSA form.
- It does not yet model lexical scopes, destructors, ownership, exceptions, async suspension, or debug locations.
- Class field declarations and property accessors are not emitted as data layout or accessor functions.
- Overload resolution has been added to static checking, but call targets in this initial IR retain source-level names and are not yet bound to unique function symbols.
- No interpreter, bytecode emitter, LLVM backend, C backend, or native executable generation exists.

## CLI

Print the validated IR for one source file:

```sh
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
```

Run the optimizer and print the optimized IR:

```sh
cargo run -p raphoc-compiler -- opt examples/hello-fa.raphoc
```

The Persian aliases are `میانی` and `بهینه`. The command runs lexical, parsing, semantic, and current type checks before lowering the syntax tree, then verifies the generated IR before optimization and printing.
