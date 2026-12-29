# Array types and indexing

This tutorial covers the array subset currently checked by the Raphoc compiler and executed by its bounded IR interpreter. The compiler does not yet emit native binaries.

## Declaring arrays

Append `[]` to an element type. Repeated suffixes declare nested arrays.

```raphoc
int[] scores = [10, 20, 30];
int[][] grid = [[1, 2], [3, 4]];
```

The same type syntax is available for fields, parameters, local variables and function return types.

## Reading and writing elements

Indexes must have the integer type. An index expression produces the array's element type.

```raphoc
int first = scores[0];
scores[1] = 25;
int cell = grid[1][0];
```

The checker rejects indexing a value known not to be an array, floating-point indexes, and assignments whose value is incompatible with the element type.

## Empty literals and contextual typing

An empty literal has no element from which to infer a type. Give it an explicit target type; `var unknown = [];` is rejected because its element type cannot be inferred:

```raphoc
int[] empty = [];
int[][] rows = [[], []];
```

When a target type is available, the checker validates each literal element against that type. For example, a derived object can be placed into a base-class array literal:

```raphoc
class Entity {}
class Player : Entity {}
Entity[] entities = [new Player()];
```

## Mutable array invariance

Array variables are invariant in their element type. A `Player[]` variable cannot be assigned to an `Entity[]` variable, even if `Player` derives from `Entity`. This prevents a caller from inserting an unrelated `Entity` into storage that is still expected to contain only `Player` values.

Array literals are checked against their declared target type element by element, so contextual construction remains possible.

## Overloads

Array parameter types participate in overload resolution. An empty literal is ambiguous if multiple overloads accept arrays with different element types; specify a typed variable to select an overload.

## Current limitations

Runtime array literals, indexed reads and indexed mutation are supported by the interpreter, with bounds errors reported at runtime. Resizing, collection APIs, immutable array views and native code generation are not implemented.
