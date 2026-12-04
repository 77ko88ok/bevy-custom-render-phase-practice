**bit_vec > BitVec**

# Module: BitVec

## Contents

**Functions**

- [`all`](#all) - Returns `true` if all bits are 1.
- [`clear`](#clear) - Clears all bits in this vector.
- [`fill`](#fill) - Assigns all bits in this vector to the given boolean value.
- [`len`](#len) - Returns the total number of bits in this vector
- [`none`](#none) - Returns `true` if all bits are 0.
- [`push`](#push) - Pushes a `bool` onto the end.
- [`reserve`](#reserve) - Reserves capacity for at least `additional` more bits to be inserted in the given

---

## bit_vec::BitVec::all

*Function*

Returns `true` if all bits are 1.

# Examples

```
use bit_vec::BitVec;

let mut bv = BitVec::from_elem(5, true);
assert_eq!(bv.all(), true);

bv.set(1, false);
assert_eq!(bv.all(), false);
```

```rust
fn all(self: &Self) -> bool
```



## bit_vec::BitVec::clear

*Function*

Clears all bits in this vector.

```rust
fn clear(self: & mut Self)
```



## bit_vec::BitVec::fill

*Function*

Assigns all bits in this vector to the given boolean value.

# Invariants

- After a call to `.fill(true)`, the result of [`all`] is `true`.
- After a call to `.fill(false)`, the result of [`none`] is `true`.

[`all`]: Self::all
[`none`]: Self::none

```rust
fn fill(self: & mut Self, bit: bool)
```



## bit_vec::BitVec::len

*Function*

Returns the total number of bits in this vector

```rust
fn len(self: &Self) -> usize
```



## bit_vec::BitVec::none

*Function*

Returns `true` if all bits are 0.

# Examples

```
use bit_vec::BitVec;

let mut bv = BitVec::from_elem(10, false);
assert_eq!(bv.none(), true);

bv.set(3, true);
assert_eq!(bv.none(), false);
```

```rust
fn none(self: &Self) -> bool
```



## bit_vec::BitVec::push

*Function*

Pushes a `bool` onto the end.

# Examples

```
use bit_vec::BitVec;

let mut bv = BitVec::new();
bv.push(true);
bv.push(false);
assert!(bv.eq_vec(&[true, false]));
```

```rust
fn push(self: & mut Self, elem: bool)
```



## bit_vec::BitVec::reserve

*Function*

Reserves capacity for at least `additional` more bits to be inserted in the given
`BitVec`. The collection may reserve more space to avoid frequent reallocations.

# Panics

Panics if the new capacity overflows `usize`.

# Examples

```
use bit_vec::BitVec;

let mut bv = BitVec::from_elem(3, false);
bv.reserve(10);
assert_eq!(bv.len(), 3);
assert!(bv.capacity() >= 13);
```

```rust
fn reserve(self: & mut Self, additional: usize)
```



