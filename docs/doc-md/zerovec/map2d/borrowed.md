**zerovec > map2d > borrowed**

# Module: map2d::borrowed

## Contents

**Structs**

- [`ZeroMap2dBorrowed`](#zeromap2dborrowed) - A borrowed-only version of [`ZeroMap2d`](super::ZeroMap2d)

---

## zerovec::map2d::borrowed::ZeroMap2dBorrowed

*Struct*

A borrowed-only version of [`ZeroMap2d`](super::ZeroMap2d)

This is useful for fully-zero-copy deserialization from non-human-readable
serialization formats. It also has the advantage that it can return references that live for
the lifetime of the backing buffer as opposed to that of the [`ZeroMap2dBorrowed`] instance.

# Examples

```
use zerovec::maps::ZeroMap2dBorrowed;

// Example byte buffer representing the map { 1: {2: "three" } }
let BINCODE_BYTES: &[u8; 47] = &[
    2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 4, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0,
    0, 0, 0, 0, 0, 0, 2, 0, 7, 0, 0, 0, 0, 0, 0, 0, 1, 0, 116, 104, 114,
    101, 101,
];

// Deserializing to ZeroMap2d requires no heap allocations.
let zero_map: ZeroMap2dBorrowed<u16, u16, str> =
    bincode::deserialize(BINCODE_BYTES)
        .expect("Should deserialize successfully");
assert_eq!(zero_map.get_2d(&1, &2), Some("three"));
```

This can be obtained from a [`ZeroMap2d`](super::ZeroMap2d) via [`ZeroMap2d::as_borrowed`](super::ZeroMap2d::as_borrowed)

**Generic Parameters:**
- 'a
- K0
- K1
- V

**Methods:**

- `fn get0<'l>(self: &'l Self, key0: &K0) -> Option<ZeroMap2dCursor<'a, 'a, K0, K1, V>>` - Gets a cursor for `key0`. If `None`, then `key0` is not in the map. If `Some`,
- `fn get0_by<'l, impl FnMut(&K0) -> Ordering>(self: &'l Self, predicate: impl Trait) -> Option<ZeroMap2dCursor<'a, 'a, K0, K1, V>>` - Binary search the map for `key0`, returning a cursor.
- `fn contains_key0(self: &Self, key0: &K0) -> bool` - Returns whether `key0` is contained in this map
- `fn get_2d(self: &Self, key0: &K0, key1: &K1) -> Option<&'a <V as >::GetType>` - Get the value associated with `key0` and `key1`, if it exists.
- `fn new() -> Self` - Creates a new, empty `ZeroMap2dBorrowed<K0, K1, V>`.
- `fn len(self: &Self) -> usize` - The number of elements in the [`ZeroMap2dBorrowed`]
- `fn is_empty(self: &Self) -> bool` - Whether the [`ZeroMap2dBorrowed`] is empty
- `fn get_copied_2d(self: &Self, key0: &K0, key1: &K1) -> Option<V>` - For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`
- `fn iter0<'l>(self: &'l Self) -> impl Trait` - Produce an ordered iterator over keys0

**Traits:** Copy

**Trait Implementations:**

- **Yokeable**
  - `fn transform(self: &'a Self) -> &'a <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'a  mut Self, f: F)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroMap2dBorrowed<'b, K0, K1, V>) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



