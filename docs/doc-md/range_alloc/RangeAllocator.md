**range_alloc > RangeAllocator**

# Module: RangeAllocator

## Contents

**Functions**

- [`allocate_range`](#allocate_range) - Allocates a sub-range of the given `length`.
- [`grow_to`](#grow_to) - Extends the allocator's range to a new end value.

---

## range_alloc::RangeAllocator::allocate_range

*Function*

Allocates a sub-range of the given `length`.

Uses a best-fit strategy: the smallest free range that can satisfy
the request is chosen to minimise fragmentation.

# Panics

Panics if `length` is zero.

# Example

```
use range_alloc::RangeAllocator;

let mut alloc = RangeAllocator::new(0..100);
let a = alloc.allocate_range(30).unwrap();
let b = alloc.allocate_range(20).unwrap();
assert_eq!(a, 0..30);
assert_eq!(b, 30..50);
```

```rust
fn allocate_range(self: & mut Self, length: T) -> Result<Range<T>, RangeAllocationError<T>>
```



## range_alloc::RangeAllocator::grow_to

*Function*

Extends the allocator's range to a new end value.

The newly added region (`old_end..new_end`) becomes available for
allocation. If the last free range is adjacent to the old end, it
is extended in place rather than creating a new entry.

# Example

```
use range_alloc::RangeAllocator;

let mut alloc = RangeAllocator::new(0..10);
alloc.allocate_range(10).unwrap();
// Out of space -- grow the pool.
alloc.grow_to(20);
let r = alloc.allocate_range(5).unwrap();
assert_eq!(r, 10..15);
```

```rust
fn grow_to(self: & mut Self, new_end: T)
```



