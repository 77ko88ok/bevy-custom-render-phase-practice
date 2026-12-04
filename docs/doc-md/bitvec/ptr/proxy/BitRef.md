**bitvec > ptr > proxy > BitRef**

# Module: ptr::proxy::BitRef

## Contents

**Functions**

- [`commit`](#commit) - Commits a bit into the proxied location.
- [`replace`](#replace) - Moves `src` into the referenced bit, returning the previous value.
- [`swap`](#swap) - Swaps the bit values of two proxies.

---

## bitvec::ptr::proxy::BitRef::commit

*Function*

Commits a bit into the proxied location.

This function writes `value` directly into the proxied location,
bypassing the cache and destroying the proxy. This eliminates the second
write done in the destructor, and allows code to be slightly faster.

```rust
fn commit(self: Self, value: bool)
```



## bitvec::ptr::proxy::BitRef::replace

*Function*

Moves `src` into the referenced bit, returning the previous value.

## Original

[`mem::replace`](core::mem::replace)

```rust
fn replace(self: & mut Self, src: bool) -> bool
```



## bitvec::ptr::proxy::BitRef::swap

*Function*

Swaps the bit values of two proxies.

## Original

[`mem::swap`](core::mem::swap)

```rust
fn swap<T2, O2>(self: & mut Self, other: & mut BitRef<Mut, T2, O2>)
```



