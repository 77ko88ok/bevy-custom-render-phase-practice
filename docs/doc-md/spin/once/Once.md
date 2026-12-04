**spin > once > Once**

# Module: once::Once

## Contents

**Functions**

- [`get`](#get) - Returns a reference to the inner value if the [`Once`] has been initialized.
- [`get_unchecked`](#get_unchecked) - Returns a reference to the inner value on the unchecked assumption that the  [`Once`] has been initialized.
- [`new`](#new) - Creates a new [`Once`].
- [`poll`](#poll) - Like [`Once::get`], but will spin if the [`Once`] is in the process of being

---

## spin::once::Once::get

*Function*

Returns a reference to the inner value if the [`Once`] has been initialized.

```rust
fn get(self: &Self) -> Option<&T>
```



## spin::once::Once::get_unchecked

*Function*

Returns a reference to the inner value on the unchecked assumption that the  [`Once`] has been initialized.

# Safety

This is *extremely* unsafe if the `Once` has not already been initialized because a reference to uninitialized
memory will be returned, immediately triggering undefined behaviour (even if the reference goes unused).
However, this can be useful in some instances for exposing the `Once` to FFI or when the overhead of atomically
checking initialization is unacceptable and the `Once` has already been initialized.

```rust
fn get_unchecked(self: &Self) -> &T
```



## spin::once::Once::new

*Function*

Creates a new [`Once`].

```rust
fn new() -> Self
```



## spin::once::Once::poll

*Function*

Like [`Once::get`], but will spin if the [`Once`] is in the process of being
initialized. If initialization has not even begun, `None` will be returned.

Note that in releases prior to `0.7`, this function was named `wait`.

# Panics

This function will panic if the [`Once`] previously panicked while attempting
to initialize. This is similar to the poisoning behaviour of `std::sync`'s
primitives.

```rust
fn poll(self: &Self) -> Option<&T>
```



