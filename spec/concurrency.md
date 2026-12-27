# Raphoc concurrency and asynchronous execution proposal

## Goals

Concurrency should be explicit, structured and compatible with the ownership model. Native programs should be able to use threads, asynchronous tasks and message passing without hidden shared mutable state.

This is a design proposal; the compiler and runtime do not implement concurrency yet.

## Execution models

- **Threads**: operating-system threads for parallel CPU work.
- **Tasks**: lightweight units of asynchronous work scheduled by a runtime executor.
- **Channels**: typed message queues for communication between tasks.
- **Synchronization**: mutexes, read/write locks, atomics and barriers with explicit semantics.

## Structured concurrency

Child tasks should be scoped to a parent task. Cancellation and failure propagation must be visible and deterministic. Detached tasks require an explicit operation and documented lifetime.

## Async syntax direction

English source may use `async` and `await`. Persian source will use `ناهمگام` and `چشم‌به‌راه`. The two spellings must map to identical task semantics.

Illustrative Persian syntax (not implemented):

```raphoc
همگانی رده بارگذار
{
    ناهمگام تهی آغاز()
    {
        خودکار پاسخ = چشم‌به‌راه شبکه.درخواست("https://example.invalid")؛
        چاپ(پاسخ.متن)؛
    }
}
```

## Safety

- Mutable data shared between threads must use an explicit synchronization or ownership abstraction.
- A task must not retain a borrowed reference beyond its valid lifetime.
- Cancellation must not silently skip required resource cleanup.
- Blocking operations must be distinguishable from asynchronous operations.
- The runtime must document executor and thread-pool behavior.

## Status

No thread API, task scheduler, async state machine, channel implementation or async type checker is available yet.
