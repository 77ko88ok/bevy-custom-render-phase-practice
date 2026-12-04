**bevy_tasks > executor**

# Module: executor

## Contents

**Structs**

- [`LocalExecutor`](#localexecutor) - Wrapper around a single-threaded async executor.

---

## bevy_tasks::executor::LocalExecutor

*Struct*

Wrapper around a single-threaded async executor.
Spawning wont generally require tasks to be `Send` and `Sync`, at the cost of
this executor itself not being `Send` or `Sync`. This makes it unsuitable for
global statics.

If need to store an executor in a global static, or send across threads,
consider using [`Executor`] instead.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`



