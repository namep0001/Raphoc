# Persian language mode

## First-class requirement

Persian mode is a complete source-language surface. A Persian-mode program must not need English keywords, English standard-library identifiers or English diagnostics to express ordinary language features.

The compiler implementation may use English internal token names and APIs. Those implementation details must never leak into Persian source examples or the Persian-facing standard library.

## Writing and direction

- Source files are UTF-8.
- Persian identifiers use Unicode identifier rules.
- The editor uses bidirectional text layout and isolates embedded numbers, punctuation and string literals correctly.
- Braces and operators retain unambiguous logical ordering.
- The compiler reports source spans against the original UTF-8 file.
- Persian and English identifiers may coexist when a project explicitly uses mixed mode.

## Initial keyword vocabulary

| English concept | Persian spelling | Meaning |
|---|---|---|
| using | استفاده | import a namespace |
| public | همگانی | public visibility |
| private | نهان | private visibility |
| protected | وابسته | protected visibility |
| class | رده | class declaration |
| struct | ساختار | value structure |
| interface | پیمان | interface declaration |
| void | تهی | no return value |
| int | عدد | integer |
| float | اعشاری | floating-point number |
| double | دوریز | double-precision number |
| string | رشته | text |
| char | نویسه | character literal or value |
| bool | درست‌نما | Boolean |
| if | اگر | conditional |
| else | وگرنه | alternative branch |
| while | تاوقتی | loop |
| for | برای | counted loop |
| return | بازگردان | return from function |
| new | نو | construct a value |
| this | این | current instance |
| static | ایستا | static member |
| true | درست | Boolean true |
| false | نادرست | Boolean false |
| null | تهی‌ارجاع | absent reference |
| break | بشکن | exit loop |
| continue | ادامه | next loop iteration |
| inferred local type (`var`) | خودکار | infer a local variable type from its initializer |\n| async | ناهمگام | asynchronous function declaration (planned) |\n| await | چشم‌به‌راه | await an asynchronous result (planned) |\n| try | بکوش | begin an error-handling region (planned) |\n| catch | بگیر | handle a matching error (planned) |\n| finally | سرانجام | execute cleanup after success or failure (planned) |\n| throw | پرتاب | raise an error (planned) |\n| using/import alias | نام‌گذاری | alias declaration (provisional) |

These are provisional language keywords. Before the grammar is frozen, native Persian speakers should review clarity, register, consistency and ambiguity. In particular, words that overlap ordinary identifiers must be escaped or revised.

## Persian standard-library surface

The Persian-facing core library will expose Persian names, for example:

| English API | Persian API | Purpose |
|---|---|---|
| Console.WriteLine | چاپ | write a line |
| Console.ReadLine | دریافت | read a line |
| Math.Abs | ریاضی.قدر | absolute value |
| Math.Sqrt | ریاضی.ریشه | square root |
| Time.DeltaTime | زمان.گام | elapsed frame time |
| Debug.Log | گزارش.ثبت | diagnostic message |

These names are design proposals, not implemented APIs. The final library must avoid leaking English class names into Persian examples.

## Persian-only example (target syntax)

```raphoc
استفاده رافوک.پایه؛

همگانی رده بازیکن : موجودیت
{
    همگانی اعشاری سرعت = ۵٫۰؛

    تهی آغاز()
    {
        چاپ("بازیکن آماده شد")؛
    }

    تهی آسیب_ببین(عدد مقدار)
    {
        جان -= مقدار؛
        اگر (جان <= ۰)
        {
            نابود()؛
        }
    }
}
```

## Numeric literals

The language should accept ASCII digits in all modes and may accept Persian and Arabic-Indic digits in Persian mode. Decimal separators and digit normalization must be specified precisely; the editor must never silently alter string contents.

## Coined terminology

New terms belong in `persian-glossary.md` with a definition, pronunciation where useful, and rationale. Coining a word is not permission to produce unnatural or inconsistent Persian. Review by fluent Persian technical writers is required before stabilization.
