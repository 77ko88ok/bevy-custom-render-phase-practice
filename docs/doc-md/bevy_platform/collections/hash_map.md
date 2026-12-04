**bevy_platform > collections > hash_map**

# Module: collections::hash_map

## Contents

**Structs**

- [`HashMap`](#hashmap) - New-type for [`HashMap`](hb::HashMap) with [`FixedHasher`] as the default hashing provider.

**Type Aliases**

- [`Entry`](#entry) - Shortcut for [`Entry`](hb::Entry) with [`FixedHasher`] as the default hashing provider.

---

## bevy_platform::collections::hash_map::Entry

*Type Alias*: `hb::Entry<'a, K, V, S>`

Shortcut for [`Entry`](hb::Entry) with [`FixedHasher`] as the default hashing provider.



## bevy_platform::collections::hash_map::HashMap

*Struct*

New-type for [`HashMap`](hb::HashMap) with [`FixedHasher`] as the default hashing provider.
Can be trivially converted to and from a [hashbrown] [`HashMap`](hb::HashMap) using [`From`].

A new-type is used instead of a type alias due to critical methods like [`new`](hb::HashMap::new)
being incompatible with Bevy's choice of default hasher.

Unlike [`hashbrown::HashMap`], [`HashMap`] defaults to [`FixedHasher`]
instead of [`RandomState`].
This provides determinism by default with an acceptable compromise to denial
of service resistance in the context of a game engine.

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty [`HashMap`] which will use the given hash builder to hash
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty [`HashMap`] with the specified capacity, using `hash_builder`
- `fn hasher(self: &Self) -> &S` - Returns a reference to the map's [`BuildHasher`], or `S` parameter.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the map can hold without reallocating.
- `fn keys(self: &Self) -> Keys<K, V>` - An iterator visiting all keys in arbitrary order.
- `fn values(self: &Self) -> Values<K, V>` - An iterator visiting all values in arbitrary order.
- `fn values_mut(self: & mut Self) -> ValuesMut<K, V>` - An iterator visiting all values mutably in arbitrary order.
- `fn iter(self: &Self) -> Iter<K, V>` - An iterator visiting all key-value pairs in arbitrary order.
- `fn iter_mut(self: & mut Self) -> IterMut<K, V>` - An iterator visiting all key-value pairs in arbitrary order,
- `fn len(self: &Self) -> usize` - Returns the number of elements in the map.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the map contains no elements.
- `fn drain(self: & mut Self) -> Drain<K, V>` - Clears the map, returning all key-value pairs as an iterator. Keeps the
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate. Keeps the
- `fn extract_if<F>(self: & mut Self, f: F) -> ExtractIf<K, V, F>` - Drains elements which are true under the given predicate,
- `fn clear(self: & mut Self)` - Clears the map, removing all key-value pairs. Keeps the allocated memory
- `fn into_keys(self: Self) -> IntoKeys<K, V>` - Creates a consuming iterator visiting all the keys in arbitrary order.
- `fn into_values(self: Self) -> IntoValues<K, V>` - Creates a consuming iterator visiting all the values in arbitrary order.
- `fn into_inner(self: Self) -> hb::HashMap<K, V, S>` - Takes the inner [`HashMap`](hb::HashMap) out of this wrapper.
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more elements to be inserted
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), hashbrown::TryReserveError>` - Tries to reserve capacity for at least `additional` more elements to be inserted
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the map as much as possible. It will drop
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity of the map with a lower limit. It will drop
- `fn entry(self: & mut Self, key: K) -> Entry<K, V, S>` - Gets the given key's corresponding entry in the map for in-place manipulation.
- `fn entry_ref<'a, 'b, Q>(self: &'a  mut Self, key: &'b Q) -> EntryRef<'a, 'b, K, Q, V, S>` - Gets the given key's corresponding entry by reference in the map for in-place manipulation.
- `fn get<Q>(self: &Self, k: &Q) -> Option<&V>` - Returns a reference to the value corresponding to the key.
- `fn get_key_value<Q>(self: &Self, k: &Q) -> Option<(&K, &V)>` - Returns the key-value pair corresponding to the supplied key.
- `fn get_key_value_mut<Q>(self: & mut Self, k: &Q) -> Option<(&K, & mut V)>` - Returns the key-value pair corresponding to the supplied key, with a mutable reference to value.
- `fn contains_key<Q>(self: &Self, k: &Q) -> bool` - Returns `true` if the map contains a value for the specified key.
- `fn get_mut<Q>(self: & mut Self, k: &Q) -> Option<& mut V>` - Returns a mutable reference to the value corresponding to the key.
- `fn get_disjoint_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<& mut V>; N]` - Attempts to get mutable references to `N` values in the map at once.
- `fn get_disjoint_key_value_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<(&K, & mut V)>; N]` - Attempts to get mutable references to `N` values in the map at once, with immutable
- `fn insert(self: & mut Self, k: K, v: V) -> Option<V>` - Inserts a key-value pair into the map.
- `fn try_insert(self: & mut Self, key: K, value: V) -> Result<& mut V, OccupiedError<K, V, S>>` - Tries to insert a key-value pair into the map, and returns
- `fn remove<Q>(self: & mut Self, k: &Q) -> Option<V>` - Removes a key from the map, returning the value at the key if the key
- `fn remove_entry<Q>(self: & mut Self, k: &Q) -> Option<(K, V)>` - Removes a key from the map, returning the stored key and value if the
- `fn allocation_size(self: &Self) -> usize` - Returns the total amount of memory allocated internally by the hash
- `fn insert_unique_unchecked(self: & mut Self, key: K, value: V) -> (&K, & mut V)` - Insert a key-value pair into the map without checking
- `fn get_disjoint_unchecked_mut<Q, const N>(self: & mut Self, keys: [&Q; N]) -> [Option<& mut V>; N]` - Attempts to get mutable references to `N` values in the map at once, without validating that
- `fn get_disjoint_key_value_unchecked_mut<Q, const N>(self: & mut Self, keys: [&Q; N]) -> [Option<(&K, & mut V)>; N]` - Attempts to get mutable references to `N` values in the map at once, with immutable
- `fn new() -> Self` - Creates an empty [`HashMap`].
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty [`HashMap`] with the specified capacity.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Extend**
  - `fn extend<U>(self: & mut Self, iter: U)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Serialize**
  - `fn serialize<T>(self: &Self, serializer: T) -> Result<<T as >::Ok, <T as >::Error>`
- **Index**
  - `fn index(self: &Self, index: T) -> &<Self as >::Output`
- **FromIterator**
  - `fn from_iter<U>(iter: U) -> Self`
- **From**
  - `fn from(value: hb::HashMap<K, V, S>) -> Self`
- **From**
  - `fn from(arr: [(K, V); N]) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



