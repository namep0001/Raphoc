# Building the compiler

## Current status

The Rust compiler crate contains an early Unicode-aware bilingual lexer and parser for a deliberately limited language subset. It supports imports, classes, structs, interfaces, top-level functions, fields, auto-properties, constructors, methods, parameters, blocks, local variables, return statements, conditionals, while/for loops, loop controls, arrays, indexing, object creation and basic expressions.

The compiler performs structural semantic checks, primitive and class-aware type checks, definite-assignment checks, class inheritance, multiple-interface contracts, dynamic interface dispatch, and static method calls with class-qualified dispatch, and overload resolution for functions, methods and constructors.

An initial control-flow IR lowers functions, methods and constructors into numbered basic blocks. Its verifier checks block structure, value definitions and uses, dominance, return-value presence, unique parameter names, and a limited set of operand types when operands are direct constants. It validates Boolean branch conditions, numeric arithmetic/comparison operands, Boolean logical operands, and supported unary operators. It cannot infer types for values from loads, calls, fields, arrays, or object construction; this is not yet a complete typed IR. The optimizer performs constant folding, cross-block propagation for immutable temporaries, constant-branch simplification and unreachable-block pruning. A bounded verified-IR interpreter executes a supported subset. Signed 64-bit integer addition, subtraction, multiplication, division, remainder, and unary negation use checked operations; overflow produces a runtime error instead of wrapping or panicking. Division by zero is rejected explicitly. Floating-point operations retain floating-point behavior. There is not yet a native code-generation backend or native executable output.

## Integer literal bases

Integer literals support decimal, binary (`0b`), octal (`0o`), and hexadecimal (`0x`) notation. Prefixes are case-insensitive; hexadecimal digits may use either letter case. Underscores may separate digits but cannot appear at the beginning, end, or in consecutive positions. The optional `L` suffix is accepted for based integers. All forms use the same signed 64-bit range, including the minimum value.

```raphoc
void main()
{
    int permissions = 0b1010_0101;
    int mask = 0xFF;
    print(permissions & mask);
    print(0o17);
    print(0x7FFF_FFFF_FFFF_FFFF);
    print(-0x8000_0000_0000_0000);
}
```

Persian source may use Persian decimal digits with the same prefixes:

```raphoc
تهی آغاز()
{
    عدد پرچم = 0b۱۰۱۰؛
    چاپ(پرچم & 0xFF)؛
}
```

## Integer literal bases

Integer literals support decimal, binary (`0b`), octal (`0o`), and hexadecimal (`0x`) notation. Prefixes are case-insensitive; hexadecimal digits may use either letter case. Underscores may separate digits but cannot appear at the beginning, end, or in consecutive positions. The optional `L` suffix is accepted for based integers. All forms use the same signed 64-bit range, including the minimum value.

```raphoc
void main()
{
    int permissions = 0b1010_0101;
    int mask = 0xFF;
    print(permissions & mask);
    print(0o17);
    print(0x7FFF_FFFF_FFFF_FFFF);
    print(-0x8000_0000_0000_0000);
}
```

Persian source may use Persian digits after the ASCII base prefix:

```raphoc
تهی آغاز()
{
    عدد پرچم = 0b۱۰۱۰؛
    چاپ(پرچم & 0xFF)؛
}
```

## Integer bitwise operations

Integer values support bitwise AND (`&`), OR (`|`), XOR (`^`), complement (`~`), left shift (`<<`), and arithmetic right shift (`>>`). These operators require signed 64-bit integer operands. Shift counts are reduced modulo 64, and right shift preserves the sign bit. Compound assignments `&=`, `|=`, `^=`, `<<=`, and `>>=` evaluate the destination once.

```raphoc
void main()
{
    int flags = 5;
    print(flags & 3);  // 1
    print(flags | 2);  // 7
    print(flags ^ 3);  // 6
    print(1 << 4);     // 16
    print(-16 >> 2);   // -4
    print(~0);         // -1
    flags <<= 2;
}
```

Persian source uses the same operators:

```raphoc
تهی آغاز()
{
    عدد پرچم = ۵؛
    چاپ(پرچم & ۳)؛
    چاپ(پرچم | ۲)؛
    چاپ(پرچم ^ ۳)؛
    چاپ(۱ << ۴)؛
    چاپ(-۱۶ >> ۲)؛
    چاپ(~۰)؛
}
```

## Increment and decrement

Prefix and postfix `++` and `--` operators are supported for numeric variables, fields, properties with both getter and setter, and array elements. The destination is evaluated once. Prefix forms return the updated value; postfix forms return the value from before the update. Integer overflow follows the checked signed 64-bit arithmetic rules.

```raphoc
void main()
{
    int value = 5;
    print(value++); // 5
    print(++value); // 7
}
```

```raphoc
تهی آغاز()
{
    عدد مقدار = ۵؛
    چاپ(مقدار++)؛
    چاپ(++مقدار)؛
}
```

## Compound remainder assignment

The `%=` operator applies integer or floating-point remainder and stores the result back into the original assignable target. The target is evaluated once, before the right-hand operand. Both operands must be numeric; remainder by zero and signed 64-bit integer overflow are runtime errors.

```raphoc
void main()
{
    int remaining = 17;
    remaining %= 5;
    print(remaining); // 2
}
```

Persian source uses the same operator:

```raphoc
تهی آغاز()
{
    عدد مانده = ۱۷؛
    مانده %= ۵؛
    چاپ(مانده)؛
}
```

## Integer arithmetic and numeric boundaries

The current interpreter represents the `int` type as a signed 64-bit integer. Its representable range is \u001b[0m`-9,223,372,036,854,775,808` through `9,223,372,036,854,775,807`. Integer literals outside that range are rejected. Arithmetic operations on two integer operands use checked 64-bit operations; addition, subtraction, multiplication, division, and remainder report a runtime overflow instead of wrapping or saturating. Division and remainder by zero are runtime errors.

The minimum signed value can be expressed without writing its out-of-range positive magnitude as a literal:

```raphoc
void main()
{
    int minimum = -9_223_372_036_854_775_807 - 1;
    print(minimum);
}
```

The Persian spelling follows the same numeric rules:

```raphoc
تهی آغاز()
{
    عدد کمینه = -۹_۲۲۳_۳۷۲_۰۳۶_۸۵۴_۷۷۵_۸۰۷ - ۱؛
    چاپ(کمینه)؛
}
```

Mixed integer/floating-point comparisons and equality checks preserve the integer's exact value where representable, rather than first rounding the integer through a floating-point conversion. Floating-point NaN comparisons follow unordered comparison semantics. These guarantees currently describe the interpreter; native backend parity remains a future acceptance requirement.


## Current bootstrap requirements

- Rust stable toolchain (edition 2021).
- Cargo.

Rust is required only because the current bootstrap compiler is implemented in Rust. This is a temporary implementation choice, not a Raphoc language requirement or the intended final toolchain. The language specification and runtime semantics belong to Raphoc.

## Long-term build rule

After the Raphoc language, runtime, standard library and native compilation path are complete, the compiler will be reimplemented in Raphoc. The self-hosted compiler must compile and rebuild itself, pass the same conformance and regression suites, and become the normal release toolchain without requiring users to install Rust. Follow the [compiler self-hosting plan](../architecture/compiler-self-hosting.md). Do not begin a line-by-line Rust translation before Raphoc can express the compiler correctly.

## Build

```sh
cargo build --workspace
```

## Run

```sh
cargo run -p raphoc-compiler -- normalize examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- tokens examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- parse examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- check examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- ir examples/hello-fa.raphoc
cargo run -p raphoc-compiler -- opt examples/hello-fa.raphoc
```

The Persian aliases for IR and optimization are `میانی` and `بهینه`.

## Build limitations

Successful validation means that the source fits the implemented subset. It does not imply full language conformance, memory safety, native performance or executable output. See the [IR specification](../../spec/intermediate-representation.md) for the current lowering model and limitations.


## Conditional expressions

Use the conditional operator to select one value from two alternatives. The condition is evaluated first, then exactly one branch is evaluated. The condition must be Boolean, and both branch types must be compatible.

```raphoc
int minimum = left < right ? left : right;
string status = connected ? "Online" : "Offline";
```

Persian source:

```raphoc
عدد کمینه = الف < ب؟ الف : ب؛
رشته وضعیت = متصل؟ "برخط" : "برون‌خط"؛
```

Conditional expressions associate from right to left, so nested alternatives can be written without extra parentheses. Persian source uses «؟» for the question mark; the colon remains «:».

## Do-while loops

A post-tested loop runs its body before checking the condition. It is useful when an operation must occur at least once. Continue evaluates the condition next, while break exits immediately.

```raphoc
void main()
{
    int attempts = 0;
    do
    {
        attempts++;
        print(attempts);
    } while (attempts < 3);
}
```

Persian source:

```raphoc
تهی آغاز()
{
    عدد تلاش = ۰؛
    انجام
    {
        تلاش++؛
        چاپ(تلاش)؛
    } تاوقتی (تلاش < ۳)؛
}
```
## Control-flow analysis

See [control-flow and return analysis](control-flow.md) for the non-fallthrough rules used when checking non-void function returns.


## Interfaces

See [interfaces and interface dispatch](interfaces.md) for supported interface declarations, implementation checks, inheritance and current limitations.


## Static methods

Static methods are declared with `static` or `ایستا`. Call them through the declaring class name:

```raphoc
رده ابزار {
    ایستا عدد جمع(عدد چپ، عدد راست) {
        بازگردان چپ + راست؛
    }

    ایستا عدد پاسخ() {
        بازگردان جمع(۴۰، ۲)؛
    }
}

تهی آغاز() {
    چاپ(ابزار.پاسخ())؛
}
```

The compiler resolves static calls separately from instance calls. A static method cannot use `this`, access instance fields without an object, or call an instance method without a receiver. Calling a static method through an instance is rejected. Static fields and static properties remain unsupported.
