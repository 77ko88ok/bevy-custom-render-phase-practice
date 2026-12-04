**bevy_platform > cell > sync_unsafe_cell**

# Module: cell::sync_unsafe_cell

## Contents

**Structs**

- [`SyncUnsafeCell`](#syncunsafecell) - [`UnsafeCell`], but [`Sync`].

---

## bevy_platform::cell::sync_unsafe_cell::SyncUnsafeCell

*Struct*

[`UnsafeCell`], but [`Sync`].

See [tracking issue](https://github.com/rust-lang/rust/issues/95439) for upcoming native impl,
which should replace this one entirely (except `from_mut`).

This is just an `UnsafeCell`, except it implements `Sync`
if `T` implements `Sync`.

`UnsafeCell` doesn't implement `Sync`, to prevent accidental misuse.
You can use `SyncUnsafeCell` instead of `UnsafeCell` to allow it to be
shared between threads, if that's intentional.
Providing proper synchronization is still the task of the user,
making this type just as unsafe to use.

See [`UnsafeCell`] for details.

**Generic Parameters:**
- T

**Methods:**

- `fn as_slice_of_cells(self: &Self) -> &[SyncUnsafeCell<T>]` - Returns a `&[SyncUnsafeCell<T>]` from a `&SyncUnsafeCell<[T]>`.
- `fn get(self: &Self) -> *mut T` - Gets a mutable pointer to the wrapped value.
- `fn get_mut(self: & mut Self) -> & mut T` - Returns a mutable reference to the underlying data.
- `fn raw_get(this: *const Self) -> *mut T` - Gets a mutable pointer to the wrapped value.
- `fn from_mut(t: & mut T) -> & mut SyncUnsafeCell<T>` - Returns a `&mut SyncUnsafeCell<T>` from a `&mut T`.
- `fn new(value: T) -> Self` - Constructs a new instance of `SyncUnsafeCell` which will wrap the specified value.
- `fn into_inner(self: Self) -> T` - Unwraps the value.

**Traits:** Sync

**Trait Implementations:**

- **From**
  - `fn from(t: T) -> SyncUnsafeCell<T>` - Creates a new `SyncUnsafeCell<T>` containing the given value.
- **Default**
  - `fn default() -> SyncUnsafeCell<T>` - Creates a new `SyncUnsafeCell` with the `Default` value for T.



