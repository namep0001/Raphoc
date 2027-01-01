# Interfaces and interface dispatch

Raphoc interfaces define instance-method and property contracts. Method signatures end with semicolons. Properties declare required get/set accessors without executable accessor bodies. Interfaces cannot declare fields, default method bodies, or constructors.

## Declaring and implementing an interface

English syntax:

```raphoc
interface IMovable
{
    int Speed();
}

class Player implements IMovable
{
    int Speed()
    {
        return 42;
    }
}

void main()
{
    IMovable actor = new Player();
    print(actor.Speed());
}
```

Persian syntax uses the same compiler and runtime pipeline:

```raphoc
پیمان حرکت
{
    عدد سرعت()؛
}

رده بازیکن پیاده‌سازی حرکت
{
    عدد سرعت()
    {
        بازگردان ۴۲؛
    }
}

تهی آغاز()
{
    حرکت بازیگر = نو بازیکن()؛
    چاپ(بازیگر.سرعت())؛
}
```

The checker verifies that the implementing class declares every required method with the same parameter types and a compatible return type. An implementation with a missing method, mismatched parameter list, incompatible return type, or static method is rejected.

Calls made through an interface-typed variable are dispatched by the runtime object's concrete class. Interface references therefore use the same call instruction and interpreter dispatch path as ordinary instance methods.

## Interface inheritance

An interface may extend one other interface. A class may inherit one base class and implement any number of interfaces using an implements clause. A concrete class must satisfy every declared interface and all inherited interface contracts. Methods inherited from its base class can satisfy an interface contract.

```raphoc
interface IRead
{
    int Read();
}

interface IReadWrite : IRead
{
    void Write(int value);
}

class MemoryCell implements IReadWrite
{
    int Read() { return 0; }
    void Write(int value) { }
}
```

## Property contracts

Interfaces can require read-only, write-only, or read/write properties. The implementing class must provide the same property type and at least the required accessors. A compatible property inherited from the base class also satisfies the contract.

```raphoc
interface IValue
{
    int Value { get; set; }
}

class ValueBox implements IValue
{
    int Value { get; set; }
}

void main()
{
    IValue value = new ValueBox();
    value.Value = 42;
    print(value.Value);
}
```

The interpreter stores supported auto-properties on the concrete object. Reads and writes through an interface-typed reference use the same verified field access operations as class-typed property access.

## Multiple interfaces and class inheritance

The class base and interface contracts are separate parts of the declaration:

```raphoc
interface IReadable { int Read(); }
interface IWritable { void Write(int value); }
class Buffer : Storage implements IReadable, IWritable
{
    int Read() { return 1; }
    void Write(int value) { }
}
```

The Persian equivalent uses the پیاده‌سازی keyword:

```raphoc
رده انبار {}
پیمان خواندنی { عدد بخوان()؛ }
پیمان نوشتنی { تهی بنویس(عدد مقدار)؛ }
رده بافر : انبار پیاده‌سازی خواندنی، نوشتنی
{
    عدد بخوان() { بازگردان ۱؛ }
    تهی بنویس(عدد مقدار) {}
}
```

The checker validates that every name in the implements list resolves to an interface, checks every contract, follows transitive interface inheritance, and recognizes implementations inherited from the base class. Assignability and overload conversion consider the full class/interface ancestry graph.

## Current limits

- A class has one declared base slot. It can extend one class or implement one interface; multiple interface lists and simultaneous class-plus-interface inheritance are not implemented.
- An interface can extend one interface.
- Interface fields, default method bodies, static interface methods, generic contracts, and explicit interface implementations are not supported.
- Interface dispatch is currently implemented in the verified-IR interpreter. A native backend does not exist yet.

The compiler rejects incomplete or incompatible interface implementations instead of deferring those errors to runtime.
