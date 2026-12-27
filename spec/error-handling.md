# Raphoc error-handling proposal

## Goals

Expected failures should be represented as values. Unexpected faults may use an exception mechanism, but must remain visible and typed at API boundaries.

This is a design proposal; the parser and runtime do not implement error handling yet.

## Result values

The standard library will provide a typed result abstraction equivalent to `Result<T, E>`, with localized Persian naming. Functions should declare when they may fail and what error type they return.

## Exception syntax direction

English source may use `try`, `catch`, `finally` and `throw`. Persian source will use:

| English | Persian |
|---|---|
| try | بکوش |
| catch | بگیر |
| finally | سرانجام |
| throw | پرتاب |
| error | خطا |
| result | نتیجه |

Illustrative Persian syntax (not implemented):

```raphoc
همگانی رده پرونده‌خوان
{
    تهی آغاز()
    {
        بکوش
        {
            خودکار متن = پرونده.خواندن("یادداشت.txt")؛
            چاپ(متن)؛
        }
        بگیر (خطا رخداد)
        {
            گزارش.خطا(رخداد.پیام)؛
        }
        سرانجام
        {
            گزارش.ثبت("پایان کار")؛
        }
    }
}
```

## Boundary rules

- Native and Python errors must be converted through explicit bridge rules.
- FFI calls must not allow foreign exceptions to unwind through native frames.
- Cleanup and resource release must occur during error propagation.
- Error messages should preserve the original source location and causal chain.

## Status

No result type, exception parser, unwinding runtime, stack trace system or localized error catalog is implemented yet.
