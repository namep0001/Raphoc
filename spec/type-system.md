# Type system and static analysis

## Status

This document describes the current compiler foundation and the rules that future milestones must preserve. The implementation is an early static checker, not a complete sound type system. In particular, generic types, immutable bindings, nullable analysis, ownership and borrow checking are not implemented. Overload resolution is implemented for functions, methods and constructors.

## Type categories

The current checker recognizes:

- `int` / `عدد`
- `float` / `اعشاری`
- `double` / `دوریز`
- `string` / `رشته`
- `char` / `نویسه`
- `bool` / `درست‌نما`
- `void` / `تهی`
- named class types
- interface names for declaration/signature checking only; interface values cannot be instantiated or dispatched
- arrays of a single element type

Struct syntax is parsed, but struct declarations are rejected by the compiler until value-copy semantics are implemented. Interface declarations currently accept method signatures only; interface fields, properties, method bodies, inheritance, instantiation and runtime dispatch are rejected.
- `null` / `تهی‌ارجاع`
- the internal unknown type used while resolving incomplete information

The Persian and English spellings resolve to the same internal type representation.

## Inference and conversions

Local variables declared with `var` / `خودکار` infer their type from an initializer. An inferred local without an initializer is rejected.

The checker permits widening from integer to floating-point types, and from float to double. Runtime numeric literals preserve their declared precision: float values use IEEE-754 binary32 and double values use IEEE-754 binary64. The f and d suffixes force the corresponding literal precision; unsuffixed decimal literals use float precision. Signed L integer suffixes are accepted. Unsigned u/ul suffixes are rejected until an unsigned runtime representation exists. Implicit narrowing is rejected.

Array literals infer an element type from their values, recursively for nested arrays. In a context with an explicit array type, empty literals (including nested empty literals) adopt the expected element type, and non-empty literals are checked element by element against that context. An empty array literal cannot initialize an inferred `var` / `خودکار` local because no element type can be inferred; declare the array type explicitly. An empty literal passed to overloaded array parameters remains ambiguous when multiple element types match. Incompatible element types are rejected. Array types can be declared with repeated suffixes such as `int[]` and `بازیکن[][]`; parameters, fields, locals and return types use the same syntax. Indexes must be integers. Array indexing returns the element type; string indexing returns a Unicode scalar character. Indexed assignment must match the array's element type, while strings are immutable and reject indexed writes. `void[]` is invalid. Mutable arrays are invariant in their element type: an array of a derived class cannot be used as an array of its base class, because writes through the base-typed reference could violate the original array's element type. Assignments between arrays therefore require identical element types; element-wise widening would require an explicit copying conversion.

## Expressions

The current checker validates numeric arithmetic, numeric comparisons, boolean logical operations, string concatenation, equality, assignment operators, unary operators and boolean conditions for `if`, `while` and `for`.

Class inheritance resolves inherited fields and methods, including members accessed through `this`. Derived class values are assignable to base-class variables, parameters and return types; the reverse conversion is rejected. Unknown base classes and inheritance cycles are rejected when the base is expected to be local. An unresolved base in a file with imports is provisionally accepted because external symbol metadata is not available yet. Constructors are not inherited. Overloaded functions, methods and constructors are resolved using argument count and conversion cost. Exact type matches rank ahead of widening conversions; ambiguous best matches and calls with no compatible candidate are rejected. Inherited method candidates participate in lookup. Known function and method calls are checked for argument count and argument types. Constructor calls are checked when constructor metadata is available. Unresolved local identifiers are rejected even when a file contains imports. Missing fields and methods on known local types are also rejected regardless of imports. Because imported symbol metadata is not implemented yet, unresolved external base types, unqualified external calls, and member access through unresolved receiver names remain provisionally permissive in files with imports; this permits imported static APIs such as `Log.Info()` while keeping unresolved names in ordinary value positions as errors. These external expressions produce an unknown type. This compatibility bridge must be replaced by real import and namespace resolution before a stable release.

## Declaration uniqueness and overload identity

A compilation unit may declare a type name only once, regardless of whether the declaration is a class, struct or interface. A top-level function name may have multiple overloads, but each overload must have a distinct ordered parameter-type list. Return type alone does not distinguish overloads. English and Persian aliases identify the same built-in type for this comparison; for example, `int` and `عدد` are identical parameter types.

Within a class, struct or interface, a field or property name may be declared only once. A field or property cannot share its name with a method. Methods may be overloaded by distinct parameter-type lists, while duplicate signatures are rejected even when parameter names or return types differ. Constructors follow the same signature rule independently of methods. Parameter names must be unique within each function, method or constructor. These checks run before symbol tables are assembled so duplicate declarations cannot silently overwrite earlier type or member metadata.

## Unsupported declaration modifiers

public is accepted. private and protected are rejected because access-control enforcement is not implemented. Static methods are retained as static in the syntax tree; this, instance-field access and unqualified class-method calls are rejected inside them. Static field/property storage and invocation of local static methods are not yet implemented and are rejected rather than being lowered as instance members.

## Declared type validation

The checker verifies that explicit local, field, property, parameter and return types refer to a built-in type or a type declared in the same compilation unit. The `void` / `تهی` type is accepted only as a function or method return type. Unknown named types and `void` value declarations are rejected.

Imported type resolution is not implemented yet. Consequently, external types must not be assumed available merely because an import statement exists.

The left side of an assignment must be a variable, field/property access, or array element. Literal values, calls and other computed expressions cannot be assignment targets. Local variables declared without an initializer are tracked by definite-assignment analysis: reading one before assignment is rejected. Declarations inside an unbraced `if`, `while` or `for` body are scoped to that body and do not leak into the surrounding block. Assignment in both branches of an `if` is recognized; assignment inside a loop is not assumed to occur because the loop may execute zero times. Compound assignment reads the previous value and therefore requires prior initialization.

## Return analysis

A non-void top-level function must guarantee a return value. The current control-flow analysis recognizes direct returns, blocks containing a guaranteed-return statement, and if/else statements whose two branches both guarantee a return. It does not yet prove loop termination or analyze every control-flow construct.

Void functions may omit a return statement. A return with a value must be compatible with the declared return type; a return without a value is valid only for void functions.

## Planned soundness milestones

1. Complete lexical name and type resolution, including imports and namespaces.
2. Reject unresolved identifiers, calls and members instead of silently assigning unknown types.
3. Add generic types and constraints; extend overload resolution with named and optional arguments.
4. Add immutable bindings and strengthen flow-sensitive analysis.
5. Define nullability and pattern matching rules.
6. Implement ownership, borrowing and lifetime analysis as specified in the memory model.
7. Add flow-sensitive narrowing and complete control-flow analysis.
8. Keep English and Persian diagnostics semantically identical while localizing their presentation.
