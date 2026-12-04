**async_lock > once_cell > OnceCell**

# Module: once_cell::OnceCell

## Contents

**Functions**

- [`set`](#set) - Try to set the value of the cell.
- [`set_blocking`](#set_blocking) - Try to set the value of the cell.

---

## async_lock::once_cell::OnceCell::set

*Function*

Try to set the value of the cell.

If the cell is already initialized, this method returns the original
value back.

# Example

```rust
use async_lock::OnceCell;

# futures_lite::future::block_on(async {
let cell = OnceCell::new();

assert_eq!(cell.set(1).await, Ok(&1));
assert_eq!(cell.get(), Some(&1));
assert_eq!(cell.set(2).await, Err(2));
# });
```

```rust
fn set(self: &Self, value: T) -> Result<&T, T>
```



## async_lock::once_cell::OnceCell::set_blocking

*Function*

Try to set the value of the cell.

If the cell is already initialized, this method returns the original
value back.

# Blocking

In contrast to the `set` method, this method blocks the current thread of
execution instead of awaiting.

This method should not be used in an asynchronous context. It is intended
to be used such that a `OnceCell` can be used in both asynchronous and synchronous contexts.
Calling this method in an asynchronous context may result in deadlocks.

# Example

```rust
use async_lock::OnceCell;

let cell = OnceCell::new();

assert_eq!(cell.set_blocking(1), Ok(&1));
assert_eq!(cell.get(), Some(&1));
assert_eq!(cell.set_blocking(2), Err(2));
```

```rust
fn set_blocking(self: &Self, value: T) -> Result<&T, T>
```



