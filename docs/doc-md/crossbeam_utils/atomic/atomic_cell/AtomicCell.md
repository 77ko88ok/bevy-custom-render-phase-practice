**crossbeam_utils > atomic > atomic_cell > AtomicCell**

# Module: atomic::atomic_cell::AtomicCell

## Contents

**Functions**

- [`is_lock_free`](#is_lock_free) - Returns `true` if operations on values of this type are lock-free.

---

## crossbeam_utils::atomic::atomic_cell::AtomicCell::is_lock_free

*Function*

Returns `true` if operations on values of this type are lock-free.

If the compiler or the platform doesn't support the necessary atomic instructions,
`AtomicCell<T>` will use global locks for every potentially concurrent atomic operation.

# Examples

```
use crossbeam_utils::atomic::AtomicCell;

// This type is internally represented as `AtomicUsize` so we can just use atomic
// operations provided by it.
assert_eq!(AtomicCell::<usize>::is_lock_free(), true);

// A wrapper struct around `isize`.
struct Foo {
    bar: isize,
}
// `AtomicCell<Foo>` will be internally represented as `AtomicIsize`.
assert_eq!(AtomicCell::<Foo>::is_lock_free(), true);

// Operations on zero-sized types are always lock-free.
assert_eq!(AtomicCell::<()>::is_lock_free(), true);

// Very large types cannot be represented as any of the standard atomic types, so atomic
// operations on them will have to use global locks for synchronization.
assert_eq!(AtomicCell::<[u8; 1000]>::is_lock_free(), false);
```

```rust
fn is_lock_free() -> bool
```



