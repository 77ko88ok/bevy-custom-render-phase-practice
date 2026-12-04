**itertools > either_or_both > EitherOrBoth**

# Module: either_or_both::EitherOrBoth

## Contents

**Functions**

- [`has_left`](#has_left) - If `Left`, or `Both`, return true. Otherwise, return false.
- [`has_right`](#has_right) - If `Right`, or `Both`, return true, otherwise, return false.
- [`or_else`](#or_else) - Returns a tuple consisting of the `l` and `r` in `Both(l, r)`, if present.

---

## itertools::either_or_both::EitherOrBoth::has_left

*Function*

If `Left`, or `Both`, return true. Otherwise, return false.

```rust
fn has_left(self: &Self) -> bool
```



## itertools::either_or_both::EitherOrBoth::has_right

*Function*

If `Right`, or `Both`, return true, otherwise, return false.

```rust
fn has_right(self: &Self) -> bool
```



## itertools::either_or_both::EitherOrBoth::or_else

*Function*

Returns a tuple consisting of the `l` and `r` in `Both(l, r)`, if present.
Otherwise, returns the wrapped value for the present element, and computes the
missing value with the supplied closure. The first argument (`l`) is used for a
missing `Left` value. The second argument (`r`) is used for a missing `Right` value.

# Examples

```
# use itertools::EitherOrBoth;
let k = 10;
assert_eq!(EitherOrBoth::Both("tree", 1).or_else(|| "stone", || 2 * k), ("tree", 1));
assert_eq!(EitherOrBoth::Left("tree").or_else(|| "stone", || 2 * k), ("tree", 20));
assert_eq!(EitherOrBoth::Right(1).or_else(|| "stone", || 2 * k), ("stone", 1));
```

```rust
fn or_else<L, R>(self: Self, l: L, r: R) -> (A, B)
```



