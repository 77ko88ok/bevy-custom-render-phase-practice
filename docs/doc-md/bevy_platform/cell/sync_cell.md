**bevy_platform > cell > sync_cell**

# Module: cell::sync_cell

## Contents

**Structs**

- [`SyncCell`](#synccell) - See [`Exclusive`](https://github.com/rust-lang/rust/issues/98407) for stdlib's upcoming implementation,

---

## bevy_platform::cell::sync_cell::SyncCell

*Struct*

See [`Exclusive`](https://github.com/rust-lang/rust/issues/98407) for stdlib's upcoming implementation,
which should replace this one entirely.

Provides a wrapper that allows making any type unconditionally [`Sync`] by only providing mutable access.

**Generic Parameters:**
- T

**Methods:**

- `fn get(self: & mut Self) -> & mut T` - Get a reference to this `SyncCell`'s inner value.
- `fn read(self: &Self) -> &T` - For types that implement [`Sync`], get shared access to this `SyncCell`'s inner value.
- `fn from_mut(r: & mut T) -> & mut SyncCell<T>` - Build a mutable reference to a `SyncCell` from a mutable reference
- `fn new(inner: T) -> Self` - Construct a new instance of a `SyncCell` from the given value.
- `fn to_inner(_: Self) -> T` - Deconstruct this `SyncCell` into its inner value.

**Traits:** Sync



