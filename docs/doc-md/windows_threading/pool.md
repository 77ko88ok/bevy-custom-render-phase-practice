**windows_threading > pool**

# Module: pool

## Contents

**Structs**

- [`Pool`](#pool) - A `Pool` object represents a private thread pool with its own thread limits.
- [`Scope`](#scope) - A scope to submit closures in.

---

## windows_threading::pool::Pool

*Struct*

A `Pool` object represents a private thread pool with its own thread limits.

This is in contrast to the default, or shared, thread pool used by the crate's `submit` function
as well as other code within the same process.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new `Pool` object.
- `fn with_scope<'env, F>(f: F)` - Convenience function for creating a new pool and calling [`scope`][Self::scope].
- `fn set_thread_limits(self: &Self, min: u32, max: u32)` - Sets the thread limits for the `Pool` object.
- `fn submit<F>(self: &Self, f: F)` - Submit the closure to the thread pool.
- `fn scope<'env, F>(self: &Self, f: F)` - Create a scope for submitting closures.
- `fn join(self: &Self)` - Waits for all submissions to finish.

**Traits:** Sync, Send

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`



## windows_threading::pool::Scope

*Struct*

A scope to submit closures in.

See [`scope`][Pool::scope] for details.

**Generic Parameters:**
- 'scope
- 'env

**Methods:**

- `fn submit<F>(self: &'scope Self, f: F)` - Submits the closure to run on the `Pool`.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



