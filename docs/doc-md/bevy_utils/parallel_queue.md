**bevy_utils > parallel_queue**

# Module: parallel_queue

## Contents

**Structs**

- [`Parallel`](#parallel) - A cohesive set of thread-local values of a given type.

---

## bevy_utils::parallel_queue::Parallel

*Struct*

A cohesive set of thread-local values of a given type.

Mutable references can be fetched if `T: Default` via [`Parallel::scope`].

**Generic Parameters:**
- T

**Methods:**

- `fn drain_into(self: & mut Self, out: & mut Vec<T>)` - Collect all enqueued items from all threads and appends them to the end of a
- `fn drain(self: & mut Self) -> impl Trait` - Drains all enqueued items from all threads and returns an iterator over them.
- `fn scope<R, impl FnOnce(&mut T) -> R>(self: &Self, f: impl Trait) -> R` - Retrieves the thread-local value for the current thread and runs `f` on it.
- `fn borrow_local_mut(self: &Self) -> impl Trait` - Mutably borrows the thread-local value.
- `fn iter_mut(self: & mut Self) -> impl Trait` - Gets a mutable iterator over all of the per-thread queues.
- `fn clear(self: & mut Self)` - Clears all of the stored thread local values.
- `fn scope_or<R, impl FnOnce() -> T, impl FnOnce(&mut T) -> R>(self: &Self, create: impl Trait, f: impl Trait) -> R` - Retrieves the thread-local value for the current thread and runs `f` on it.
- `fn borrow_local_mut_or<impl FnOnce() -> T>(self: &Self, create: impl Trait) -> impl Trait` - Mutably borrows the thread-local value.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



