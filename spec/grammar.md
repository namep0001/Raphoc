# Initial Raphoc grammar

This document records the grammar currently accepted by the parser prototype. It is intentionally a subset, not the complete language specification. English and Persian keyword spellings map to the same token kinds.

## Lexical forms

- Identifiers: Unicode alphabetic start, followed by Unicode alphanumeric characters, underscore or zero-width non-joiner.
- Integer and decimal literals: ASCII, Persian or Arabic-Indic digits, optional exponent and validated suffixes. Floating literals accept one `f`/`F` or `d`/`D` suffix; integer literals accept `u`/`U`, `l`/`L`, or one of each in either order. Repeated and incompatible suffixes are rejected.
- Strings: double-quoted, with `\\n`, `\\r`, `\\t`, `\\0`, `\\\\`, `\\\"`, `\\'` and Unicode scalar escapes of the form `\\u{HEX}`. Unicode escapes accept one to six hexadecimal digits and must identify a valid Unicode scalar value (surrogates and values above U+10FFFF are rejected). Interpolated strings begin with `$\"`.
- Character literals: single-quoted, containing exactly one Unicode scalar value or one supported backslash escape, including `\\u{HEX}`.
- Comments: `// line` and `/* block */`.
- Operators: arithmetic, comparison, logical, assignment and member-access punctuation supported by the lexer. Persian source may use «؛» for statement termination, «،» for argument separation and «؟» as the conditional operator.

## Grammar subset (EBNF)

```ebnf
program        = { import | class-declaration | struct-declaration | interface-declaration | function-declaration } ;
function-declaration = [ modifier ] type identifier "(" [ parameters ] ")" block ;
import         = "using" [ "از" ] qualified-name ";" ;
qualified-name = identifier { "." identifier } ;
class-declaration = [ modifier ] "class" identifier [ ":" identifier ]
                    "{" { member } "}" ;
struct-declaration = [ modifier ] "struct" identifier "{" { member } "}" ;
interface-declaration = [ modifier ] "interface" identifier [ ":" identifier ]
                        "{" { member-signature } "}" ;
member-signature = type identifier "(" [ parameters ] ")" ";" ;
member         = { modifier }
                 ( identifier "(" [ parameters ] ")" block
                 | type identifier
                   ( "(" [ parameters ] ")" block
                   | "{" accessor { accessor } "}"
                   | [ "=" expression ] ";" ) ) ;
accessor       = ("get" | "set" | "دریافت" | "گماردن") [ block | ";" ] ;
parameters     = parameter { "," parameter } ;
parameter      = type identifier ;
type           = ( identifier | "void" | "int" | "float" | "double" | "string" | "bool" | "var" ) { "[" "]" } ;
modifier       = "public" | "private" | "protected" | "static" ;
block          = "{" { statement } "}" ;
statement      = block | "return" [ expression ] ";"
               | "if" "(" expression ")" statement [ "else" statement ]
               | "while" "(" expression ")" statement
               | "do" statement "while" "(" expression ")" ";"
               | "for" "(" [ for-initializer ] ";" [ expression ] ";" [ expression ] ")" statement
               | "break" ";" | "continue" ";"
               | type identifier [ "=" expression ] ";"
               | expression ";" ;
for-initializer = type identifier [ "=" expression ] | expression ;
expression     = prefix { postfix | binary-operation } [ "?" expression ":" expression ] ;
prefix         = identifier | number | string | character | boolean | null | "this"
               | "new" type "(" [ arguments ] ")"
               | "[" [ arguments ] "]"
               | ( "!" | "-" | "+" | "~" | "++" | "--" ) expression
               | "(" expression ")" ;
postfix        = "." identifier | "(" [ arguments ] ")" | "[" expression "]" | "++" | "--" ;
arguments      = expression { "," expression } ;
```

The grammar above uses canonical English token names for readability. Persian source uses the equivalent Persian spellings listed in [the Persian language specification](persian-language.md). The parser also accepts constructors whose name matches the containing class, counted `for` loops with optional initializer, condition and increment clauses, and `do … while` loops whose body executes before the condition is tested. Prefix and postfix increment/decrement operators are supported for numeric assignable expressions. It recognizes `break` and `continue` statements and rejects them outside a loop. Auto-properties with `get`/`set` or `دریافت`/`گماردن` accessors are supported; accessor bodies are currently skipped rather than semantically compiled. The parser supports array literals, indexed access and repeated array type suffixes such as `int[]` and `بازیکن[][]`. The type checker enforces invariant element types for mutable arrays; full collection semantics are not implemented. It does not yet support generic types, exceptions or lambdas. Interface declarations currently support method signatures only; interface conformance and implementation checking are not yet available.

## Conditional expressions

The conditional expression evaluates its condition first, then evaluates exactly one branch. Its condition must be Boolean. The selected branch determines the resulting value; branch types must be compatible. Nested conditionals associate from right to left.

```raphoc
int larger = left > right ? left : right;\n\n// Persian spelling\nعدد بزرگتر = الف > ب ؟ الف : ب؛
```

## Expression precedence

From lowest to highest, matching the parser:

1. Assignment: '=', '+=', '-=', '*=', '/=', '%=', '&=', '|=', '^=', '<<=', '>>=' (right associative).
2. Logical OR: '||'.
3. Logical AND: '&&'.
4. Bitwise OR: '|'.
5. Bitwise XOR: '^'.
6. Bitwise AND: '&'.
7. Equality: '==', '!='.
8. Comparison: '<', '>', '<=', '>='.
9. Shifts: '<<', '>>'.
10. Addition: '+', '-'.
11. Multiplication: '*', '/', '%'.
12. Conditional: '? :' (right associative).\n13. Prefix: '!', '-', '+', '~', '++', '--'.

Postfix member access, calls, indexing, '++' and '--' bind more tightly than prefix operators.
## Stability

No grammar rule is stable until it has parser tests, diagnostic tests, and an entry in the normative language specification.
