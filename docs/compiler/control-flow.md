# Control-flow and return analysis

Raphoc checks that every path through a non-void function either returns a value or cannot reach the end of the function.

## Returning paths

A direct `return` terminates the current path. A block is complete when its sequential statements leave no path that can continue beyond the block. An `if` statement is complete only when every reachable branch is complete. Literal `true` and `false` conditions select the corresponding branch for reachability and definite-assignment analysis; an unknown condition without an `else` retains a path that skips its body.

## Infinite loops

A `while` loop with the literal condition `true`, or a `for` loop with an omitted condition or literal `true`, is treated as non-fallthrough when no `break` can exit that loop.

A `break` inside a nested loop belongs to the nested loop and does not make the enclosing loop fall through. Breaks in branches proven unreachable by literal Boolean conditions do not count as exits. The same reachability result is used by definite-assignment analysis so assignments in an unreachable branch cannot initialize a variable. A conditional break from the loop being analyzed does create a possible path to the statement after the loop, so the function still needs a return on that path.

Examples (English syntax):

```raphoc
int answer()
{
    while (true)
    {
        return 42;
    }
}
```

A diverging function is also valid because it cannot reach its closing brace:

```raphoc
int waitForever()
{
    for (;;)
    {
        continue;
    }
}
```

This analysis is deliberately conservative. It recognizes literal `true` and omitted `for` conditions; it does not evaluate arbitrary expressions or prove loop termination. Runtime behavior remains subject to the normal loop semantics.
