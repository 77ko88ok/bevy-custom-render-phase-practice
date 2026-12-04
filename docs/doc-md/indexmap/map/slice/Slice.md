**indexmap > map > slice > Slice**

# Module: map::slice::Slice

## Contents

**Functions**

- [`keys`](#keys) - Return an iterator over the keys of the map slice.
- [`split_at_checked`](#split_at_checked) - Divides one slice into two at an index.
- [`split_at_mut_checked`](#split_at_mut_checked) - Divides one mutable slice into two at an index.

---

## indexmap::map::slice::Slice::keys

*Function*

Return an iterator over the keys of the map slice.

```rust
fn keys(self: &Self) -> Keys<K, V>
```



## indexmap::map::slice::Slice::split_at_checked

*Function*

Divides one slice into two at an index.

Returns `None` if `index > len`.

```rust
fn split_at_checked(self: &Self, index: usize) -> Option<(&Self, &Self)>
```



## indexmap::map::slice::Slice::split_at_mut_checked

*Function*

Divides one mutable slice into two at an index.

Returns `None` if `index > len`.

```rust
fn split_at_mut_checked(self: & mut Self, index: usize) -> Option<(& mut Self, & mut Self)>
```



