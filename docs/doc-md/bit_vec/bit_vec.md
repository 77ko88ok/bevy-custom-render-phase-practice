**bit_vec**

# Module: bit_vec

## Contents

**Structs**

- [`BitVec`](#bitvec) - The bitvector type.
- [`Blocks`](#blocks) - An iterator over the blocks of a `BitVec`.
- [`IntoIter`](#intoiter)
- [`Iter`](#iter) - An iterator for `BitVec`.
- [`IterMut`](#itermut) - An iterator for mutable references to the bits in a `BitVec`.
- [`MutBorrowedBit`](#mutborrowedbit)

**Traits**

- [`BitBlock`](#bitblock) - Abstracts over a pile of bits (basically unsigned primitives)

---

## bit_vec::BitBlock

*Trait*

Abstracts over a pile of bits (basically unsigned primitives)

**Methods:**

- `bits`: How many bits it has
- `bytes`: How many bytes it has
- `from_byte`: Convert a byte into this type (lowest-order bits set)
- `count_ones`: Count the number of 1's in the bitwise repr
- `count_zeros`: Count the number of 0's in the bitwise repr
- `zero`: Get `0`
- `one`: Get `1`



## bit_vec::BitVec

*Struct*

The bitvector type.

# Examples

```
use bit_vec::BitVec;

let mut bv = BitVec::from_elem(10, false);

// insert all primes less than 10
bv.set(2, true);
bv.set(3, true);
bv.set(5, true);
bv.set(7, true);
println!("{:?}", bv);
println!("total bits set to true: {}", bv.iter().filter(|x| *x).count());

// flip all values in bitvector, producing non-primes less than 10
bv.negate();
println!("{:?}", bv);
println!("total bits set to true: {}", bv.iter().filter(|x| *x).count());

// reset bitvector to empty
bv.fill(false);
println!("{:?}", bv);
println!("total bits set to true: {}", bv.iter().filter(|x| *x).count());
```

**Generic Parameters:**
- B

**Methods:**

- `fn new() -> Self` - Creates an empty `BitVec`.
- `fn from_elem(len: usize, bit: bool) -> Self` - Creates a `BitVec` that holds `nbits` elements, setting each element
- `fn with_capacity(capacity: usize) -> Self` - Constructs a new, empty `BitVec` with the specified capacity.
- `fn from_bytes(bytes: &[u8]) -> Self` - Transforms a byte-vector into a `BitVec`. Each byte becomes eight bits,
- `fn from_fn<F>(len: usize, f: F) -> Self` - Creates a `BitVec` of the specified length where the value at each index
- `fn new_general() -> Self` - Creates an empty `BitVec`.
- `fn from_elem_general(len: usize, bit: bool) -> Self` - Creates a `BitVec` that holds `nbits` elements, setting each element
- `fn with_capacity_general(capacity: usize) -> Self` - Constructs a new, empty `BitVec` with the specified capacity.
- `fn from_bytes_general(bytes: &[u8]) -> Self` - Transforms a byte-vector into a `BitVec`. Each byte becomes eight bits,
- `fn from_fn_general<F>(len: usize, f: F) -> Self` - Creates a `BitVec` of the specified length where the value at each index
- `fn blocks(self: &Self) -> Blocks<B>` - Iterator over the underlying blocks of data
- `fn storage(self: &Self) -> &[B]` - Exposes the raw block storage of this `BitVec`.
- `fn storage_mut(self: & mut Self) -> & mut Vec<B>` - Exposes the raw block storage of this `BitVec`.
- `fn get(self: &Self, i: usize) -> Option<bool>` - Retrieves the value at index `i`, or `None` if the index is out of bounds.
- `fn get_unchecked(self: &Self, i: usize) -> bool` - Retrieves the value at index `i`, without doing bounds checking.
- `fn get_mut(self: & mut Self, index: usize) -> Option<MutBorrowedBit<B>>` - Retrieves a smart pointer to the value at index `i`, or `None` if the index is out of bounds.
- `fn get_unchecked_mut(self: & mut Self, index: usize) -> MutBorrowedBit<B>` - Retrieves a smart pointer to the value at index `i`, without doing bounds checking.
- `fn set(self: & mut Self, i: usize, x: bool)` - Sets the value of a bit at an index `i`.
- `fn set_all(self: & mut Self)` - Sets all bits to 1.
- `fn negate(self: & mut Self)` - Flips all bits.
- `fn union(self: & mut Self, other: &Self) -> bool` - Calculates the union of two bitvectors. This acts like the bitwise `or`
- `fn intersect(self: & mut Self, other: &Self) -> bool` - Calculates the intersection of two bitvectors. This acts like the
- `fn or(self: & mut Self, other: &Self) -> bool` - Calculates the bitwise `or` of two bitvectors.
- `fn and(self: & mut Self, other: &Self) -> bool` - Calculates the bitwise `and` of two bitvectors.
- `fn difference(self: & mut Self, other: &Self) -> bool` - Calculates the difference between two bitvectors.
- `fn xor(self: & mut Self, other: &Self) -> bool` - Calculates the xor of two bitvectors.
- `fn nand(self: & mut Self, other: &Self) -> bool` - Calculates the nand of two bitvectors.
- `fn nor(self: & mut Self, other: &Self) -> bool` - Calculates the nor of two bitvectors.
- `fn xnor(self: & mut Self, other: &Self) -> bool` - Calculates the xnor of two bitvectors.
- `fn all(self: &Self) -> bool` - Returns `true` if all bits are 1.
- `fn count_ones(self: &Self) -> u64` - Returns the number of ones in the binary representation.
- `fn count_zeros(self: &Self) -> u64` - Returns the number of zeros in the binary representation.
- `fn iter(self: &Self) -> Iter<B>` - Returns an iterator over the elements of the vector in order.
- `fn iter_mut(self: & mut Self) -> IterMut<B>` - Returns an iterator over mutable smart pointers to the elements of the vector in order.
- `fn append(self: & mut Self, other: & mut Self)` - Moves all bits from `other` into `Self`, leaving `other` empty.
- `fn split_off(self: & mut Self, at: usize) -> Self` - Splits the `BitVec` into two at the given bit,
- `fn none(self: &Self) -> bool` - Returns `true` if all bits are 0.
- `fn any(self: &Self) -> bool` - Returns `true` if any bit is 1.
- `fn to_bytes(self: &Self) -> Vec<u8>` - Organises the bits into bytes, such that the first bit in the
- `fn eq_vec(self: &Self, v: &[bool]) -> bool` - Compares a `BitVec` to a slice of `bool`s.
- `fn truncate(self: & mut Self, len: usize)` - Shortens a `BitVec`, dropping excess elements.
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more bits to be inserted in the given
- `fn reserve_exact(self: & mut Self, additional: usize)` - Reserves the minimum capacity for exactly `additional` more bits to be inserted in the
- `fn capacity(self: &Self) -> usize` - Returns the capacity in bits for this bit vector. Inserting any
- `fn grow(self: & mut Self, n: usize, value: bool)` - Grows the `BitVec` in-place, adding `n` copies of `value` to the `BitVec`.
- `fn pop(self: & mut Self) -> Option<bool>` - Removes the last bit from the `BitVec`, and returns it. Returns `None` if the `BitVec` is empty.
- `fn push(self: & mut Self, elem: bool)` - Pushes a `bool` onto the end.
- `fn len(self: &Self) -> usize` - Returns the total number of bits in this vector
- `fn set_len(self: & mut Self, len: usize)` - Sets the number of bits that this `BitVec` considers initialized.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no bits in this vector
- `fn clear(self: & mut Self)` - Clears all bits in this vector.
- `fn fill(self: & mut Self, bit: bool)` - Assigns all bits in this vector to the given boolean value.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the underlying storage as much as
- `fn insert(self: & mut Self, at: usize, bit: bool)` - Inserts a given bit at index `at`, shifting all bits after by one
- `fn remove(self: & mut Self, at: usize) -> bool` - Remove a bit at index `at`, shifting all bits after by one.
- `fn remove_all(self: & mut Self)` - Removes all bits in this vector.
- `fn push_within_capacity(self: & mut Self, bit: bool) -> Result<(), bool>` - Appends an element if there is sufficient spare capacity, otherwise an error is returned

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **Extend**
  - `fn extend<I>(self: & mut Self, iterable: I)`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, i: usize) -> &bool`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **IntoIterator**
  - `fn into_iter(self: Self) -> IntoIter<B>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`



## bit_vec::Blocks

*Struct*

An iterator over the blocks of a `BitVec`.

**Generic Parameters:**
- 'a
- B

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<B>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<B>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## bit_vec::IntoIter

*Struct*

**Generic Parameters:**
- B

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<bool>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<bool>`



## bit_vec::Iter

*Struct*

An iterator for `BitVec`.

**Generic Parameters:**
- 'a
- B

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<bool>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<bool>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bit_vec::IterMut

*Struct*

An iterator for mutable references to the bits in a `BitVec`.

**Generic Parameters:**
- 'a
- B

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## bit_vec::MutBorrowedBit

*Struct*

**Generic Parameters:**
- 'a
- B

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



