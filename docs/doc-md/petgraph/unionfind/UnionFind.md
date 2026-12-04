**petgraph > unionfind > UnionFind**

# Module: unionfind::UnionFind

## Contents

**Functions**

- [`reserve`](#reserve) - Reserves capacity for at least `additional` more elements to be inserted
- [`try_reserve`](#try_reserve) - Tries to reserve capacity for at least `additional` more elements to be inserted
- [`with_capacity`](#with_capacity) - Constructs a new, empty `UnionFind<K>` with at least the specified capacity.

---

## petgraph::unionfind::UnionFind::reserve

*Function*

Reserves capacity for at least `additional` more elements to be inserted
in the given `UnionFind<K>`. The collection may reserve more space to
speculatively avoid frequent reallocations. After calling `reserve`,
capacity will be greater than or equal to `self.len() + additional`.
Does nothing if capacity is already sufficient.

# Panics

Panics if the new capacity exceeds `isize::MAX` _bytes_.

# Examples

```
use petgraph::unionfind::UnionFind;

let mut uf: UnionFind<u32> = UnionFind::new(3);
uf.reserve(10);
assert!(uf.capacity() >= 13);
```

```rust
fn reserve(self: & mut Self, additional: usize)
```



## petgraph::unionfind::UnionFind::try_reserve

*Function*

Tries to reserve capacity for at least `additional` more elements to be inserted
in the given `UnionFind<K>`. The collection may reserve more space to speculatively avoid
frequent reallocations. After calling `try_reserve`, capacity will be
greater than or equal to `self.len() + additional` if it returns
`Ok(())`. Does nothing if capacity is already sufficient. This method
preserves the contents even if an error occurs.

# Errors

If the capacity overflows, or the allocator reports a failure, then an error
is returned.

```rust
fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>
```



## petgraph::unionfind::UnionFind::with_capacity

*Function*

Constructs a new, empty `UnionFind<K>` with at least the specified capacity.

This acts similarly to [`Vec::with_capacity`].

```rust
fn with_capacity(capacity: usize) -> Self
```



