**crc32fast > Hasher**

# Module: Hasher

## Contents

**Functions**

- [`combine`](#combine) - Combine the hash state with the hash state for the subsequent block of bytes.
- [`new`](#new) - Create a new `Hasher`.
- [`new_with_initial`](#new_with_initial) - Create a new `Hasher` with an initial CRC32 state.
- [`new_with_initial_len`](#new_with_initial_len) - Create a new `Hasher` with an initial CRC32 state.
- [`reset`](#reset) - Reset the hash state.

---

## crc32fast::Hasher::combine

*Function*

Combine the hash state with the hash state for the subsequent block of bytes.

```rust
fn combine(self: & mut Self, other: &Self)
```



## crc32fast::Hasher::new

*Function*

Create a new `Hasher`.

This will perform a CPU feature detection at runtime to select the most
optimal implementation for the current processor architecture.

```rust
fn new() -> Self
```



## crc32fast::Hasher::new_with_initial

*Function*

Create a new `Hasher` with an initial CRC32 state.

This works just like `Hasher::new`, except that it allows for an initial
CRC32 state to be passed in.

```rust
fn new_with_initial(init: u32) -> Self
```



## crc32fast::Hasher::new_with_initial_len

*Function*

Create a new `Hasher` with an initial CRC32 state.

As `new_with_initial`, but also accepts a length (in bytes). The
resulting object can then be used with `combine` to compute `crc(a ||
b)` from `crc(a)`, `crc(b)`, and `len(b)`.

```rust
fn new_with_initial_len(init: u32, amount: u64) -> Self
```



## crc32fast::Hasher::reset

*Function*

Reset the hash state.

```rust
fn reset(self: & mut Self)
```



