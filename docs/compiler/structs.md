# Structs and value semantics

Raphoc structs are value types. Classes remain reference types. The compiler lowers both to runtime objects, but the interpreter copies struct values at value boundaries.

## Declaration

```raphoc
struct Point
{
    int X;
    int Y;

    int Sum()
    {
        return X + Y;
    }
}

void main()
{
    Point point = new Point();
    point.X = 20;
    point.Y = 22;
    print(point.Sum());
}
```

The Persian syntax uses `ساختار`, `عدد`, `بازگردان`, and `آغاز`. Structs may also implement multiple interfaces using `پیاده‌سازی`; their concrete methods dispatch through interface-typed references.

## Interface contracts

Structs can implement multiple interfaces. Interface assignment still copies the struct value at the assignment boundary, while method calls dispatch to the concrete struct implementation.

```raphoc
interface IPosition
{
    int ReadX();
}

struct Point implements IPosition
{
    int X;
    int ReadX() { return X; }
}

void main()
{
    IPosition position = new Point();
    print(position.ReadX());
}
```

## Copy boundaries

A struct value is copied when it is:

- Assigned to another local variable.
- Stored in a field or property.
- Passed as a function or method argument.
- Returned from a function or method.
- Inserted into an array or read from an array element.
- Read from a field containing a struct.

Struct equality compares field values recursively. Class equality continues to compare object identity. Nested struct fields are initialized as independent zero-valued struct instances and copied recursively. Nested member assignment preserves the original lvalue path, so changing a field inside a copied nested struct changes that copy only. Recursive by-value layouts are rejected during type checking; arrays and class references can break recursive layouts.

Class instances and arrays retain reference identity when assigned or passed. A struct containing a class reference therefore copies the struct while retaining the referenced class object.

## Runtime scope

Struct value-copy semantics are implemented by the verified-IR interpreter. The IR carries the set of declared struct types so runtime copies distinguish structs from classes.

The current implementation does not yet provide native code generation, generic structs, static fields, or generic structs. Structs currently use the same constructor/member syntax as classes, with value-copy behavior applied at the interpreter boundaries above.
