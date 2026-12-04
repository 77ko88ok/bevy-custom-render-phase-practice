**zerovec > map > borrowed**

# Module: map::borrowed

## Contents

**Structs**

- [`ZeroMapBorrowed`](#zeromapborrowed) - A borrowed-only version of [`ZeroMap`](super::ZeroMap)

---

## zerovec::map::borrowed::ZeroMapBorrowed

*Struct*

A borrowed-only version of [`ZeroMap`](super::ZeroMap)

This is useful for fully-zero-copy deserialization from non-human-readable
serialization formats. It also has the advantage that it can return references that live for
the lifetime of the backing buffer as opposed to that of the [`ZeroMapBorrowed`] instance.

# Examples

```
use zerovec::maps::ZeroMapBorrowed;

// Example byte buffer representing the map { 1: "one" }
let BINCODE_BYTES: &[u8; 25] = &[
    4, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 1, 0, 111,
    110, 101,
];

// Deserializing to ZeroMap requires no heap allocations.
let zero_map: ZeroMapBorrowed<u32, str> =
    bincode::deserialize(BINCODE_BYTES)
        .expect("Should deserialize successfully");
assert_eq!(zero_map.get(&1), Some("one"));
```

This can be obtained from a [`ZeroMap`](super::ZeroMap) via [`ZeroMap::as_borrowed`](super::ZeroMap::as_borrowed)

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn iter(self: Self) -> impl Trait` - Produce an ordered iterator over key-value pairs
- `fn iter_keys(self: Self) -> impl Trait` - Produce an ordered iterator over keys
- `fn iter_values(self: Self) -> impl Trait` - Produce an iterator over values, ordered by keys
- `fn get(self: Self, key: &K) -> Option<&'a <V as >::GetType>` - Get the value associated with `key`, if it exists.
- `fn get_by<impl FnMut(&K) -> Ordering>(self: Self, predicate: impl Trait) -> Option<&'a <V as >::GetType>` - Binary search the map with `predicate` to find a key, returning the value.
- `fn contains_key(self: Self, key: &K) -> bool` - Returns whether `key` is contained in this map
- `fn new() -> Self` - Creates a new, empty `ZeroMapBorrowed<K, V>`.
- `fn len(self: Self) -> usize` - The number of elements in the [`ZeroMapBorrowed`]
- `fn is_empty(self: Self) -> bool` - Whether the [`ZeroMapBorrowed`] is empty
- `fn iter_copied(self: Self) -> impl Trait` - Similar to [`Self::iter()`] except it returns a direct copy of the keys values instead of references
- `fn get_copied(self: Self, key: &K) -> Option<V>` - For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`
- `fn get_copied_by<impl FnMut(&K) -> Ordering>(self: Self, predicate: impl Trait) -> Option<V>` - For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`
- `fn iter_copied_values(self: Self) -> impl Trait` - Similar to [`Self::iter()`] except it returns a direct copy of the values instead of references

**Traits:** Copy

**Trait Implementations:**

- **Yokeable**
  - `fn transform(self: &'a Self) -> &'a <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'a  mut Self, f: F)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroMapBorrowed<'b, K, V>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



