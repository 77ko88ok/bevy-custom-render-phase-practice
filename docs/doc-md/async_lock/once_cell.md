**async_lock > once_cell**

# Module: once_cell

## Contents

**Structs**

- [`OnceCell`](#oncecell) - A memory location that can be written to at most once.

---

## async_lock::once_cell::OnceCell

*Struct*

A memory location that can be written to at most once.

A `OnceCell` can be used to store a single value, and only once. However,
once the value is stored, it can be accessed directly through a reference
instead of needing an RAII guard like `Mutex` or `RwLock`.

# Examples

This structure is useful for a variety of patterns, most notably for one-time
initialization.

```rust
use async_lock::OnceCell;

# struct Foobar;

async fn very_expensive_initialization() -> Foobar {
    // Imagine this is very expensive to initialize,
    // for instance, it requires a network request or
    // a database call.
    # Foobar
}

struct LazyFoobar {
    inner: OnceCell<Foobar>,
}

impl LazyFoobar {
    fn new() -> Self {
        Self {
            inner: OnceCell::new(),
        }
    }

    async fn load(&self) -> &Foobar {
        self.inner.get_or_init(|| async {
            very_expensive_initialization().await
        }).await
    }
}
```

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> Self` - Create a new, uninitialized `OnceCell`.
- `fn is_initialized(self: &Self) -> bool` - Tell whether or not the cell is initialized.
- `fn get(self: &Self) -> Option<&T>` - Get a reference to the inner value, or `None` if the value
- `fn get_mut(self: & mut Self) -> Option<& mut T>` - Get a mutable reference to the inner value, or `None` if the value
- `fn take(self: & mut Self) -> Option<T>` - Take the value out of this `OnceCell`, moving it back to the uninitialized
- `fn into_inner(self: Self) -> Option<T>` - Convert this `OnceCell` into the inner value, if it is initialized.
- `fn wait(self: &Self) -> &T` - Wait for the cell to be initialized, and then return a reference to the
- `fn wait_blocking(self: &Self) -> &T` - Wait for the cell to be initialized, and then return a reference to the
- `fn get_or_try_init<E, Fut, impl FnOnce() -> Fut>(self: &Self, closure: impl Trait) -> Result<&T, E>` - Either get the value or initialize it with the given closure.
- `fn get_or_try_init_blocking<E, impl FnOnce() -> Result<T, E>>(self: &Self, closure: impl Trait) -> Result<&T, E>` - Either get the value or initialize it with the given closure.
- `fn get_or_init<Fut, impl FnOnce() -> Fut>(self: &Self, closure: impl Trait) -> &T` - Either get the value or initialize it with the given closure.
- `fn get_or_init_blocking<impl FnOnce() -> T + Unpin>(self: &Self, closure: impl Trait) -> &T` - Either get the value or initialize it with the given closure.
- `fn set(self: &Self, value: T) -> Result<&T, T>` - Try to set the value of the cell.
- `fn try_set(self: &Self, value: T) -> Result<(), T>` - Try to set the value of the cell, without blocking.
- `fn set_blocking(self: &Self, value: T) -> Result<&T, T>` - Try to set the value of the cell.
- `fn get_unchecked(self: &Self) -> &T` - Get a reference to the inner value.

**Traits:** Sync, Send

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(value: T) -> Self` - Create a new, initialized `OnceCell` from an existing value.



