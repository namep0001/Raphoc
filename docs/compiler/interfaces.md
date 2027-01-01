# Interfaces and interface dispatch

Raphoc interfaces define instance-method contracts. An interface declaration contains method signatures terminated by semicolons; it has no executable method bodies, fields, properties, or constructors.

## Declaring and implementing an interface

English syntax:

```raphoc
interface IMovable
{
    int Speed();
}

class Player : IMovable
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

رده بازیکن : حرکت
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

An interface may extend one other interface. A concrete class implementing the derived interface must implement methods declared by it and all inherited interface contracts.

```raphoc
interface IRead
{
    int Read();
}

interface IReadWrite : IRead
{
    void Write(int value);
}

class MemoryCell : IReadWrite
{
    int Read() { return 0; }
    void Write(int value) { }
}
```

## Current limits

- A class has one declared base slot. It can extend one class or implement one interface; multiple interface lists and simultaneous class-plus-interface inheritance are not implemented.
- An interface can extend one interface.
- Interface properties, fields, default method bodies, static interface methods, generic contracts, and explicit interface implementations are not supported.
- Interface dispatch is currently implemented in the verified-IR interpreter. A native backend does not exist yet.

The compiler rejects incomplete or incompatible interface implementations instead of deferring those errors to runtime.
