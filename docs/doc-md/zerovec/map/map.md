**zerovec > map > map**

# Module: map::map

## Contents

**Structs**

- [`ZeroMap`](#zeromap) - A zero-copy map datastructure, built on sorted binary-searchable [`ZeroVec`]

---

## zerovec::map::map::ZeroMap

*Struct*

A zero-copy map datastructure, built on sorted binary-searchable [`ZeroVec`]
and [`VarZeroVec`].

This type, like [`ZeroVec`] and [`VarZeroVec`], is able to zero-copy
deserialize from appropriately formatted byte buffers. It is internally copy-on-write, so it can be mutated
afterwards as necessary.

Internally, a `ZeroMap` is a zero-copy vector for keys paired with a zero-copy vector for
values, sorted by the keys. Therefore, all types used in `ZeroMap` need to work with either
[`ZeroVec`] or [`VarZeroVec`].

This does mean that for fixed-size data, one must use the regular type (`u32`, `u8`, `char`, etc),
whereas for variable-size data, `ZeroMap` will use the dynamically sized version (`str` not `String`,
`ZeroSlice` not `ZeroVec`, `FooULE` not `Foo` for custom types)

# Examples

```
use zerovec::ZeroMap;

#[derive(serde::Serialize, serde::Deserialize)]
struct Data<'a> {
    #[serde(borrow)]
    map: ZeroMap<'a, u32, str>,
}

let mut map = ZeroMap::new();
map.insert(&1, "one");
map.insert(&2, "two");
map.insert(&4, "four");

let data = Data { map };

let bincode_bytes =
    bincode::serialize(&data).expect("Serialization should be successful");

// Will deserialize without any allocations
let deserialized: Data = bincode::deserialize(&bincode_bytes)
    .expect("Deserialization should be successful");

assert_eq!(data.map.get(&1), Some("one"));
assert_eq!(data.map.get(&2), Some("two"));
```

[`VarZeroVec`]: crate::VarZeroVec

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn get_copied(self: &Self, key: &K) -> Option<V>` - For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`.
- `fn get_copied_by<impl FnMut(&K) -> Ordering>(self: &Self, predicate: impl Trait) -> Option<V>` - Binary search the map with `predicate` to find a key, returning the value.
- `fn new() -> Self` - Creates a new, empty `ZeroMap<K, V>`.
- `fn with_capacity(capacity: usize) -> Self` - Construct a new [`ZeroMap`] with a given capacity
- `fn as_borrowed(self: &'a Self) -> ZeroMapBorrowed<'a, K, V>` - Obtain a borrowed version of this map
- `fn len(self: &Self) -> usize` - The number of elements in the [`ZeroMap`]
- `fn is_empty(self: &Self) -> bool` - Whether the [`ZeroMap`] is empty
- `fn clear(self: & mut Self)` - Remove all elements from the [`ZeroMap`]
- `fn reserve(self: & mut Self, additional: usize)` - Reserve capacity for `additional` more elements to be inserted into
- `fn insert_var_v<VE>(self: & mut Self, key: &K, value: &VE) -> Option<Box<V>>` - Same as `insert()`, but allows using [`EncodeAsVarULE`](crate::ule::EncodeAsVarULE)
- `fn iter<'b>(self: &'b Self) -> impl Trait` - Produce an ordered iterator over key-value pairs
- `fn iter_keys<'b>(self: &'b Self) -> impl Trait` - Produce an ordered iterator over keys
- `fn iter_values<'b>(self: &'b Self) -> impl Trait` - Produce an iterator over values, ordered by keys
- `fn cast_zv_k_unchecked<P>(self: Self) -> ZeroMap<'a, P, V>` - Cast a `ZeroMap<K, V>` to `ZeroMap<P, V>` where `K` and `P` are [`AsULE`] types
- `fn try_convert_zv_k_unchecked<P>(self: Self) -> Result<ZeroMap<'a, P, V>, UleError>` - Convert a `ZeroMap<K, V>` to `ZeroMap<P, V>` where `K` and `P` are [`AsULE`] types
- `fn get(self: &Self, key: &K) -> Option<&<V as >::GetType>` - Get the value associated with `key`, if it exists.
- `fn get_by<impl FnMut(&K) -> Ordering>(self: &Self, predicate: impl Trait) -> Option<&<V as >::GetType>` - Binary search the map with `predicate` to find a key, returning the value.
- `fn contains_key(self: &Self, key: &K) -> bool` - Returns whether `key` is contained in this map
- `fn insert(self: & mut Self, key: &K, value: &V) -> Option<<V as >::OwnedType>` - Insert `value` with `key`, returning the existing value if it exists.
- `fn remove(self: & mut Self, key: &K) -> Option<<V as >::OwnedType>` - Remove the value at `key`, returning it if it exists.
- `fn try_append<'b>(self: & mut Self, key: &'b K, value: &'b V) -> Option<(&'b K, &'b V)>` - Appends `value` with `key` to the end of the underlying vector, returning
- `fn iter_copied<'b>(self: &'b Self) -> impl Trait` - Similar to [`Self::iter()`] except it returns a direct copy of the keys values instead of references
- `fn cast_zv_v_unchecked<P>(self: Self) -> ZeroMap<'a, K, P>` - Cast a `ZeroMap<K, V>` to `ZeroMap<K, P>` where `V` and `P` are [`AsULE`] types
- `fn try_convert_zv_v_unchecked<P>(self: Self) -> Result<ZeroMap<'a, K, P>, UleError>` - Convert a `ZeroMap<K, V>` to `ZeroMap<K, P>` where `V` and `P` are [`AsULE`] types
- `fn iter_copied_values<'b>(self: &'b Self) -> impl Trait` - Similar to [`Self::iter()`] except it returns a direct copy of the values instead of references

**Trait Implementations:**

- **From**
  - `fn from(other: ZeroMapBorrowed<'a, K, V>) -> Self`
- **ZeroFrom**
  - `fn zero_from(other: &'zf ZeroMap<'s, K, V>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroMap<'b, K, V>) -> bool`
- **Yokeable**
  - `fn transform(self: &'a Self) -> &'a <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'a  mut Self, f: F)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`



