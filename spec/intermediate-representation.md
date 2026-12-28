# Intermediate representation

## Status

Raphoc has an initial control-flow intermediate representation (IR), an AST lowering pass, a structural verifier, a conservative constant optimizer, and a bounded interpreter for a supported subset of verified IR. The IR remains a compiler-internal prototype. It is not LLVM IR, machine code, bytecode, or a stable executable format. There is no register allocator, stable runtime ABI, or native backend yet.

## Function model

The current IR module contains top-level functions, class methods, and constructors. Methods use a qualified display name such as `Player::Move`; constructors use `Player::new`. Field initializers and language-defined default field values are lowered into constructor assignments. Classes without explicit constructors receive a synthetic zero-argument constructor. Parameter types and return types are retained as source-level names. Parameter and local variable names are lowered to unique internal identifiers so nested lexical scopes and shadowing do not collide.

Each function contains numbered basic blocks. Block zero is the entry block. A block contains an ordered instruction sequence and a terminator.

## Values and instructions

Instructions produce monotonically numbered temporary values where a result is needed. The current instruction set covers constants, local loads and stores, the current instance, unary and binary operations, object construction, field reads and writes, direct and indirect calls, array construction, and indexed reads and writes.

Assignment lowering evaluates the destination before the right-hand side and evaluates a compound-assignment destination only once.

## Control flow

Terminators currently include `Return`, `Jump`, `Branch` with a condition and two destination blocks, and `Unreachable`.

The lowering pass creates basic blocks for `if/else`, `while`, and counted `for` loops. A loop-target stack routes `break` to the loop exit and `continue` to the condition or increment block as appropriate. Branches whose two arms terminate produce an unreachable merge block.

## Verification

Before printing IR, the compiler verifies unique block IDs, a valid entry block, existing branch targets, terminators, unique temporary definitions, valid value references, same-block definition order, and cross-block dominance. It also checks return-value presence and unique parameter names. Function metadata validation rejects empty function names, return types, and parameter names. Instruction-shape validation rejects unsupported unary/binary operators and empty local, field, object-type, or direct-callee names.

A conservative operand-type check is now applied to constants and local loads whose every store has a known, compatible type:
- Branch conditions must be Boolean constants.
- Directly known operands of subtraction, multiplication, division, modulo, and ordered comparisons must be numeric. Addition accepts known numeric operands or two known strings, preserving the front-end's string-concatenation rule; a known string/numeric mismatch is rejected.
- Each directly known operand of logical operators is independently required to be Boolean, even when the other operand is dynamic.
- Unary logical negation requires a Boolean constant; unary numeric signs require numeric constants.
- Equality checks reject known incompatible constant categories, while allowing null comparisons.
- Numeric constants retain `int`, `float`, or `double` categories, including Persian digits and the Persian decimal separator. Numeric operators accept known numeric categories; array indices must be known integers; array literals reject incompatible known element categories while allowing numeric widening.
- Return statements reject known values that cannot be converted to the declared primitive return type. Numeric widening follows the current front-end rules (int to float/double, and float to double); string, character, and Boolean values must match their corresponding primitive return type. Null values are accepted for reference-like return types.

Local type propagation is deliberately conservative: if any store to a local is unknown or incompatible, that local remains untyped because the current IR does not preserve lexical-scope identities. Unique direct calls to top-level functions are checked for argument count, and primitive return types are propagated to their call results. Void-returning direct calls are prevented from being used as value operands. Overloaded direct calls remain unresolved at this IR layer because call targets are not bound to unique symbols. The interpreter selects among candidates using preserved parameter types and runtime argument values, including primitive numeric widening; ambiguous or unsupported conversions fail at runtime. This runtime selection is not a substitute for static symbol binding in a future typed IR or native backend. Calls through receivers or function values, field access, array access, and object construction do not yet carry verified result types. Parameter types, field types, full array element typing, and general instruction constraints remain unchecked. This is still an early validation layer, not a complete typed IR.

## Optimization

The conservative optimizer folds supported constant unary and binary expressions, propagates immutable temporary constants across basic blocks, simplifies branches with known Boolean conditions, and removes blocks unreachable from the function entry. Cross-block propagation relies on the verifier's dominance rule. Mutable local contents through `Load`/`Store` are not propagated. General dead-code elimination and instruction scheduling are not implemented.

## Current limitations

The IR is not fully typed or in SSA form. It does not retain an explicit lexical-scope tree; the lowering pass encodes local identity through unique internal names. Destructors, ownership, exceptions, async suspension, and debug locations are not modeled. Class field declarations are not retained as a typed data layout; supported field defaults and initializers are emitted as constructor assignments. Auto-properties are represented by instance storage and initialized by generated constructors; custom accessor bodies are not lowered. The front end rejects writes to getter-only properties, but setter-only read enforcement is not yet complete. Overload resolution exists in static checking, but IR call targets retain source-level names rather than unique function symbols. The interpreter executes scalar operations, direct unambiguous calls, branches, loops, arrays, supported constructors and instance methods, with bounded steps and call depth. Indirect calls, overload binding in IR, virtual dispatch, property accessors, bytecode emission, LLVM/C backends and native executable generation are not implemented.

## CLI

Print validated IR:

```sh
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
```

Optimize and print IR:

```sh
cargo run -p raphoc-compiler -- opt examples/hello-fa.raphoc
```

Persian aliases are `میانی` and `بهینه`.
