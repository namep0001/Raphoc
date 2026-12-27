# Intermediate representation

## Status

Raphoc now has an initial control-flow intermediate representation (IR) and an AST lowering pass. This is a compiler-internal prototype. It is not LLVM IR, machine code, bytecode, or an executable format. The IR has no optimizer, verifier, register allocator, runtime ABI, or backend yet.

## Function model

The current IR module contains top-level functions, class methods, and constructors. Methods use a qualified display name such as \`Player::Move\`; constructors use \`Player::new\`. Function parameters and return types are retained as source-level names.

Each function contains numbered basic blocks. Block zero is the entry block. A block contains an ordered instruction sequence and an optional terminator.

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

- \`Return\`
- \`Jump\`
- \`Branch\` with a condition and two destination blocks
- \`Unreachable\`

The lowering pass creates basic blocks for \`if/else\`, \`while\`, and counted \`for\` loops. A loop-target stack routes \`break\` to the loop exit and \`continue\` to the condition or increment block as appropriate. Branches whose two arms terminate produce an unreachable merge block.

## Current limitations

- The IR is not typed or in SSA form. The verifier therefore cannot yet validate operand types, call signatures, or instruction-specific type constraints.
- It does not yet model lexical scopes, destructors, ownership, exceptions, async suspension, or debug locations.
- Class field declarations and property accessors are not emitted as data layout or accessor functions.
- Overload resolution has been added to static checking, but call targets in this initial IR retain source-level names and are not yet bound to unique function symbols.
- No interpreter, bytecode emitter, LLVM backend, C backend, or native executable generation exists.

## CLI

Print the validated IR for one source file:

\`\`\`sh
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
\`\`\`

The Persian alias is:

\`\`\`sh
cargo run -p raphoc-compiler -- میانی examples/hello-fa.raphoc
\`\`\`

The command runs lexical, parsing, semantic, and current type checks before lowering the syntax tree, then verifies the generated IR before printing it.
