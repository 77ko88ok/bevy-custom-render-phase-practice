**zerovec > map2d > map**

# Module: map2d::map

## Contents

**Structs**

- [`ZeroMap2d`](#zeromap2d) - A zero-copy, two-dimensional map datastructure .

---

## zerovec::map2d::map::ZeroMap2d

*Struct*

A zero-copy, two-dimensional map datastructure .

This is an extension of [`ZeroMap`] that supports two layers of keys. For example,
to map a pair of an integer and a string to a buffer, you can write:

```
# use zerovec::ZeroMap2d;
ZeroMap2d::<u32, str, [u8]>::new();
```

Internally, `ZeroMap2d` stores four zero-copy vectors, one for each type argument plus
one more to match between the two vectors of keys.

# Examples

```
use zerovec::ZeroMap2d;

// Example byte buffer representing the map { 1: {2: "three" } }
let BINCODE_BYTES: &[u8; 47] = &[
    2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 4, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0,
    0, 0, 0, 0, 0, 0, 2, 0, 7, 0, 0, 0, 0, 0, 0, 0, 1, 0, 116, 104, 114,
    101, 101,
];

// Deserializing to ZeroMap requires no heap allocations.
let zero_map: ZeroMap2d<u16, u16, str> =
    bincode::deserialize(BINCODE_BYTES)
        .expect("Should deserialize successfully");
assert_eq!(zero_map.get_2d(&1, &2), Some("three"));
```

[`VarZeroVec`]: crate::VarZeroVec
[`ZeroMap`]: crate::ZeroMap

**Generic Parameters:**
- 'a
- K0
- K1
- V

**Methods:**

- `fn new() -> Self` - Creates a new, empty `ZeroMap2d`.
- `fn with_capacity(capacity: usize) -> Self` - Construct a new [`ZeroMap2d`] with a given capacity
- `fn as_borrowed(self: &'a Self) -> ZeroMap2dBorrowed<'a, K0, K1, V>` - Obtain a borrowed version of this map
- `fn len(self: &Self) -> usize` - The number of values in the [`ZeroMap2d`]
- `fn is_empty(self: &Self) -> bool` - Whether the [`ZeroMap2d`] is empty
- `fn clear(self: & mut Self)` - Remove all elements from the [`ZeroMap2d`]
- `fn reserve(self: & mut Self, additional: usize)` - Reserve capacity for `additional` more elements to be inserted into
- `fn iter0<'l>(self: &'l Self) -> impl Trait` - Produce an ordered iterator over keys0, which can then be used to get an iterator
- `fn get_copied_2d(self: &Self, key0: &K0, key1: &K1) -> Option<V>` - For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`
- `fn get_2d(self: &Self, key0: &K0, key1: &K1) -> Option<&<V as >::GetType>` - Get the value associated with `key0` and `key1`, if it exists.
- `fn insert(self: & mut Self, key0: &K0, key1: &K1, value: &V) -> Option<<V as >::OwnedType>` - Insert `value` with `key`, returning the existing value if it exists.
- `fn remove(self: & mut Self, key0: &K0, key1: &K1) -> Option<<V as >::OwnedType>` - Remove the value at `key`, returning it if it exists.
- `fn try_append<'b>(self: & mut Self, key0: &'b K0, key1: &'b K1, value: &'b V) -> Option<(&'b K0, &'b K1, &'b V)>` - Appends `value` with `key` to the end of the underlying vector, returning
- `fn get0<'l>(self: &'l Self, key0: &K0) -> Option<ZeroMap2dCursor<'l, 'a, K0, K1, V>>` - Gets a cursor for `key0`. If `None`, then `key0` is not in the map. If `Some`,
- `fn get0_by<'l, impl FnMut(&K0) -> Ordering>(self: &'l Self, predicate: impl Trait) -> Option<ZeroMap2dCursor<'l, 'a, K0, K1, V>>` - Binary search the map for `key0`, returning a cursor.
- `fn contains_key0(self: &Self, key0: &K0) -> bool` - Returns whether `key0` is contained in this map

**Trait Implementations:**

- **Yokeable**
  - `fn transform(self: &'a Self) -> &'a <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'a  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroMap2d<'b, K0, K1, V>) -> bool`
- **ZeroFrom**
  - `fn zero_from(other: &'zf ZeroMap2d<'s, K0, K1, V>) -> Self`
- **From**
  - `fn from(other: ZeroMap2dBorrowed<'a, K0, K1, V>) -> Self`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Default**
  - `fn default() -> Self`



