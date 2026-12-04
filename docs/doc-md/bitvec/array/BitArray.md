**bitvec > array > BitArray**

# Module: array::BitArray

## Contents

**Functions**

- [`as_bitslice`](#as_bitslice) - Explicitly views the bit-array as a bit-slice.
- [`as_mut_bitslice`](#as_mut_bitslice) - Explicitly views the bit-array as a mutable bit-slice.
- [`as_raw_mut_slice`](#as_raw_mut_slice) - Views the bit-array as a mutable slice of its underlying memory
- [`as_raw_slice`](#as_raw_slice) - Views the bit-array as a slice of its underlying memory elements.

---

## bitvec::array::BitArray::as_bitslice

*Function*

Explicitly views the bit-array as a bit-slice.

```rust
fn as_bitslice(self: &Self) -> &BitSlice<<A as >::Store, O>
```



## bitvec::array::BitArray::as_mut_bitslice

*Function*

Explicitly views the bit-array as a mutable bit-slice.

```rust
fn as_mut_bitslice(self: & mut Self) -> & mut BitSlice<<A as >::Store, O>
```



## bitvec::array::BitArray::as_raw_mut_slice

*Function*

Views the bit-array as a mutable slice of its underlying memory
elements.

```rust
fn as_raw_mut_slice(self: & mut Self) -> & mut [<A as >::Store]
```



## bitvec::array::BitArray::as_raw_slice

*Function*

Views the bit-array as a slice of its underlying memory elements.

```rust
fn as_raw_slice(self: &Self) -> &[<A as >::Store]
```



