**bit_set > BitSet**

# Module: BitSet

## Contents

**Functions**

- [`difference_with`](#difference_with) - Makes this bit vector the difference with the specified other bit vector
- [`intersect_with`](#intersect_with) - Intersects in-place with the specified other bit vector.
- [`make_empty`](#make_empty) - Removes all elements of this set.
- [`reset`](#reset) - Resets this set to an empty state.
- [`symmetric_difference_with`](#symmetric_difference_with) - Makes this bit vector the symmetric difference with the specified other
- [`union_with`](#union_with) - Unions in-place with the specified other bit vector.

---

## bit_set::BitSet::difference_with

*Function*

Makes this bit vector the difference with the specified other bit vector
in-place.

# Examples

```
use bit_set::BitSet;

let a   = 0b01101000;
let b   = 0b10100000;
let a_b = 0b01001000; // a - b
let b_a = 0b10000000; // b - a

let mut bva = BitSet::from_bytes(&[a]);
let bvb = BitSet::from_bytes(&[b]);
let bva_b = BitSet::from_bytes(&[a_b]);
let bvb_a = BitSet::from_bytes(&[b_a]);

bva.difference_with(&bvb);
assert_eq!(bva, bva_b);

let bva = BitSet::from_bytes(&[a]);
let mut bvb = BitSet::from_bytes(&[b]);

bvb.difference_with(&bva);
assert_eq!(bvb, bvb_a);
```

```rust
fn difference_with(self: & mut Self, other: &Self)
```



## bit_set::BitSet::intersect_with

*Function*

Intersects in-place with the specified other bit vector.

# Examples

```
use bit_set::BitSet;

let a   = 0b01101000;
let b   = 0b10100000;
let res = 0b00100000;

let mut a = BitSet::from_bytes(&[a]);
let b = BitSet::from_bytes(&[b]);
let res = BitSet::from_bytes(&[res]);

a.intersect_with(&b);
assert_eq!(a, res);
```

```rust
fn intersect_with(self: & mut Self, other: &Self)
```



## bit_set::BitSet::make_empty

*Function*

Removes all elements of this set.

Different from [`reset`] only in that the capacity is preserved.

[`reset`]: Self::reset

```rust
fn make_empty(self: & mut Self)
```



## bit_set::BitSet::reset

*Function*

Resets this set to an empty state.

Different from [`make_empty`] only in that the capacity may NOT be preserved.

[`make_empty`]: Self::make_empty

```rust
fn reset(self: & mut Self)
```



## bit_set::BitSet::symmetric_difference_with

*Function*

Makes this bit vector the symmetric difference with the specified other
bit vector in-place.

# Examples

```
use bit_set::BitSet;

let a   = 0b01101000;
let b   = 0b10100000;
let res = 0b11001000;

let mut a = BitSet::from_bytes(&[a]);
let b = BitSet::from_bytes(&[b]);
let res = BitSet::from_bytes(&[res]);

a.symmetric_difference_with(&b);
assert_eq!(a, res);
```

```rust
fn symmetric_difference_with(self: & mut Self, other: &Self)
```



## bit_set::BitSet::union_with

*Function*

Unions in-place with the specified other bit vector.

# Examples

```
use bit_set::BitSet;

let a   = 0b01101000;
let b   = 0b10100000;
let res = 0b11101000;

let mut a = BitSet::from_bytes(&[a]);
let b = BitSet::from_bytes(&[b]);
let res = BitSet::from_bytes(&[res]);

a.union_with(&b);
assert_eq!(a, res);
```

```rust
fn union_with(self: & mut Self, other: &Self)
```



