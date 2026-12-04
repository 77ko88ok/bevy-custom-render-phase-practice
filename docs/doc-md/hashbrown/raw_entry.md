**hashbrown > raw_entry**

# Module: raw_entry

## Contents

**Structs**

- [`RawEntryBuilder`](#rawentrybuilder) - A builder for computing where in a [`HashMap`] a key-value pair would be stored.
- [`RawEntryBuilderMut`](#rawentrybuildermut) - A builder for computing where in a [`HashMap`] a key-value pair would be stored.
- [`RawOccupiedEntryMut`](#rawoccupiedentrymut) - A view into an occupied entry in a `HashMap`.
- [`RawVacantEntryMut`](#rawvacantentrymut) - A view into a vacant entry in a `HashMap`.

**Enums**

- [`RawEntryMut`](#rawentrymut) - A view into a single entry in a map, which may either be vacant or occupied.

---

## hashbrown::raw_entry::RawEntryBuilder

*Struct*

A builder for computing where in a [`HashMap`] a key-value pair would be stored.

See the [`HashMap::raw_entry`] docs for usage examples.

[`HashMap::raw_entry`]: struct.HashMap.html#method.raw_entry

# Examples

```
use hashbrown::hash_map::{HashMap, RawEntryBuilder};
use core::hash::{BuildHasher, Hash};

let mut map = HashMap::new();
map.extend([(1, 10), (2, 20), (3, 30)]);

fn compute_hash<K: Hash + ?Sized, S: BuildHasher>(hash_builder: &S, key: &K) -> u64 {
    use core::hash::Hasher;
    let mut state = hash_builder.build_hasher();
    key.hash(&mut state);
    state.finish()
}

for k in 0..6 {
    let hash = compute_hash(map.hasher(), &k);
    let v = map.get(&k).cloned();
    let kv = v.as_ref().map(|v| (&k, v));

    println!("Key: {} and value: {:?}", k, v);
    let builder: RawEntryBuilder<_, _, _> = map.raw_entry();
    assert_eq!(builder.from_key(&k), kv);
    assert_eq!(map.raw_entry().from_hash(hash, |q| *q == k), kv);
    assert_eq!(map.raw_entry().from_key_hashed_nocheck(hash, &k), kv);
}
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Methods:**

- `fn from_key<Q>(self: Self, k: &Q) -> Option<(&'a K, &'a V)>` - Access an immutable entry by key.
- `fn from_key_hashed_nocheck<Q>(self: Self, hash: u64, k: &Q) -> Option<(&'a K, &'a V)>` - Access an immutable entry by a key and its hash.
- `fn from_hash<F>(self: Self, hash: u64, is_match: F) -> Option<(&'a K, &'a V)>` - Access an immutable entry by hash and matching function.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::raw_entry::RawEntryBuilderMut

*Struct*

A builder for computing where in a [`HashMap`] a key-value pair would be stored.

See the [`HashMap::raw_entry_mut`] docs for usage examples.

[`HashMap::raw_entry_mut`]: struct.HashMap.html#method.raw_entry_mut

# Examples

```
use hashbrown::hash_map::{RawEntryBuilderMut, RawEntryMut::Vacant, RawEntryMut::Occupied};
use hashbrown::HashMap;
use core::hash::{BuildHasher, Hash};

let mut map = HashMap::new();
map.extend([(1, 11), (2, 12), (3, 13), (4, 14), (5, 15), (6, 16)]);
assert_eq!(map.len(), 6);

fn compute_hash<K: Hash + ?Sized, S: BuildHasher>(hash_builder: &S, key: &K) -> u64 {
    use core::hash::Hasher;
    let mut state = hash_builder.build_hasher();
    key.hash(&mut state);
    state.finish()
}

let builder: RawEntryBuilderMut<_, _, _> = map.raw_entry_mut();

// Existing key
match builder.from_key(&6) {
    Vacant(_) => unreachable!(),
    Occupied(view) => assert_eq!(view.get(), &16),
}

for key in 0..12 {
    let hash = compute_hash(map.hasher(), &key);
    let value = map.get(&key).cloned();
    let key_value = value.as_ref().map(|v| (&key, v));

    println!("Key: {} and value: {:?}", key, value);

    match map.raw_entry_mut().from_key(&key) {
        Occupied(mut o) => assert_eq!(Some(o.get_key_value()), key_value),
        Vacant(_) => assert_eq!(value, None),
    }
    match map.raw_entry_mut().from_key_hashed_nocheck(hash, &key) {
        Occupied(mut o) => assert_eq!(Some(o.get_key_value()), key_value),
        Vacant(_) => assert_eq!(value, None),
    }
    match map.raw_entry_mut().from_hash(hash, |q| *q == key) {
        Occupied(mut o) => assert_eq!(Some(o.get_key_value()), key_value),
        Vacant(_) => assert_eq!(value, None),
    }
}

assert_eq!(map.len(), 6);
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Methods:**

- `fn from_hash<F>(self: Self, hash: u64, is_match: F) -> RawEntryMut<'a, K, V, S, A>` - Creates a `RawEntryMut` from the given hash and matching function.
- `fn from_key<Q>(self: Self, k: &Q) -> RawEntryMut<'a, K, V, S, A>` - Creates a `RawEntryMut` from the given key.
- `fn from_key_hashed_nocheck<Q>(self: Self, hash: u64, k: &Q) -> RawEntryMut<'a, K, V, S, A>` - Creates a `RawEntryMut` from the given key and its hash.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::raw_entry::RawEntryMut

*Enum*

A view into a single entry in a map, which may either be vacant or occupied.

This is a lower-level version of [`Entry`].

This `enum` is constructed through the [`raw_entry_mut`] method on [`HashMap`],
then calling one of the methods of that [`RawEntryBuilderMut`].

[`HashMap`]: struct.HashMap.html
[`Entry`]: enum.Entry.html
[`raw_entry_mut`]: struct.HashMap.html#method.raw_entry_mut
[`RawEntryBuilderMut`]: struct.RawEntryBuilderMut.html

# Examples

```
use core::hash::{BuildHasher, Hash};
use hashbrown::hash_map::{HashMap, RawEntryMut, RawOccupiedEntryMut};

let mut map = HashMap::new();
map.extend([('a', 1), ('b', 2), ('c', 3)]);
assert_eq!(map.len(), 3);

fn compute_hash<K: Hash + ?Sized, S: BuildHasher>(hash_builder: &S, key: &K) -> u64 {
    use core::hash::Hasher;
    let mut state = hash_builder.build_hasher();
    key.hash(&mut state);
    state.finish()
}

// Existing key (insert)
let raw: RawEntryMut<_, _, _> = map.raw_entry_mut().from_key(&'a');
let _raw_o: RawOccupiedEntryMut<_, _, _> = raw.insert('a', 10);
assert_eq!(map.len(), 3);

// Nonexistent key (insert)
map.raw_entry_mut().from_key(&'d').insert('d', 40);
assert_eq!(map.len(), 4);

// Existing key (or_insert)
let hash = compute_hash(map.hasher(), &'b');
let kv = map
    .raw_entry_mut()
    .from_key_hashed_nocheck(hash, &'b')
    .or_insert('b', 20);
assert_eq!(kv, (&mut 'b', &mut 2));
*kv.1 = 20;
assert_eq!(map.len(), 4);

// Nonexistent key (or_insert)
let hash = compute_hash(map.hasher(), &'e');
let kv = map
    .raw_entry_mut()
    .from_key_hashed_nocheck(hash, &'e')
    .or_insert('e', 50);
assert_eq!(kv, (&mut 'e', &mut 50));
assert_eq!(map.len(), 5);

// Existing key (or_insert_with)
let hash = compute_hash(map.hasher(), &'c');
let kv = map
    .raw_entry_mut()
    .from_hash(hash, |q| q == &'c')
    .or_insert_with(|| ('c', 30));
assert_eq!(kv, (&mut 'c', &mut 3));
*kv.1 = 30;
assert_eq!(map.len(), 5);

// Nonexistent key (or_insert_with)
let hash = compute_hash(map.hasher(), &'f');
let kv = map
    .raw_entry_mut()
    .from_hash(hash, |q| q == &'f')
    .or_insert_with(|| ('f', 60));
assert_eq!(kv, (&mut 'f', &mut 60));
assert_eq!(map.len(), 6);

println!("Our HashMap: {:?}", map);

let mut vec: Vec<_> = map.iter().map(|(&k, &v)| (k, v)).collect();
// The `Iter` iterator produces items in arbitrary order, so the
// items must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [('a', 10), ('b', 20), ('c', 30), ('d', 40), ('e', 50), ('f', 60)]);
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Variants:**
- `Occupied(RawOccupiedEntryMut<'a, K, V, S, A>)` - An occupied entry.
- `Vacant(RawVacantEntryMut<'a, K, V, S, A>)` - A vacant entry.

**Methods:**

- `fn insert(self: Self, key: K, value: V) -> RawOccupiedEntryMut<'a, K, V, S, A>` - Sets the value of the entry, and returns a `RawOccupiedEntryMut`.
- `fn or_insert(self: Self, default_key: K, default_val: V) -> (&'a  mut K, &'a  mut V)` - Ensures a value is in the entry by inserting the default if empty, and returns
- `fn or_insert_with<F>(self: Self, default: F) -> (&'a  mut K, &'a  mut V)` - Ensures a value is in the entry by inserting the result of the default function if empty,
- `fn and_modify<F>(self: Self, f: F) -> Self` - Provides in-place mutable access to an occupied entry before any
- `fn and_replace_entry_with<F>(self: Self, f: F) -> Self` - Provides shared access to the key and owned access to the value of

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::raw_entry::RawOccupiedEntryMut

*Struct*

A view into an occupied entry in a `HashMap`.
It is part of the [`RawEntryMut`] enum.

[`RawEntryMut`]: enum.RawEntryMut.html

# Examples

```
use core::hash::{BuildHasher, Hash};
use hashbrown::hash_map::{HashMap, RawEntryMut, RawOccupiedEntryMut};

let mut map = HashMap::new();
map.extend([("a", 10), ("b", 20), ("c", 30)]);

fn compute_hash<K: Hash + ?Sized, S: BuildHasher>(hash_builder: &S, key: &K) -> u64 {
    use core::hash::Hasher;
    let mut state = hash_builder.build_hasher();
    key.hash(&mut state);
    state.finish()
}

let _raw_o: RawOccupiedEntryMut<_, _, _> = map.raw_entry_mut().from_key(&"a").insert("a", 100);
assert_eq!(map.len(), 3);

// Existing key (insert and update)
match map.raw_entry_mut().from_key(&"a") {
    RawEntryMut::Vacant(_) => unreachable!(),
    RawEntryMut::Occupied(mut view) => {
        assert_eq!(view.get(), &100);
        let v = view.get_mut();
        let new_v = (*v) * 10;
        *v = new_v;
        assert_eq!(view.insert(1111), 1000);
    }
}

assert_eq!(map[&"a"], 1111);
assert_eq!(map.len(), 3);

// Existing key (take)
let hash = compute_hash(map.hasher(), &"c");
match map.raw_entry_mut().from_key_hashed_nocheck(hash, &"c") {
    RawEntryMut::Vacant(_) => unreachable!(),
    RawEntryMut::Occupied(view) => {
        assert_eq!(view.remove_entry(), ("c", 30));
    }
}
assert_eq!(map.raw_entry().from_key(&"c"), None);
assert_eq!(map.len(), 2);

let hash = compute_hash(map.hasher(), &"b");
match map.raw_entry_mut().from_hash(hash, |q| *q == "b") {
    RawEntryMut::Vacant(_) => unreachable!(),
    RawEntryMut::Occupied(view) => {
        assert_eq!(view.remove_entry(), ("b", 20));
    }
}
assert_eq!(map.get(&"b"), None);
assert_eq!(map.len(), 1);
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Methods:**

- `fn key(self: &Self) -> &K` - Gets a reference to the key in the entry.
- `fn key_mut(self: & mut Self) -> & mut K` - Gets a mutable reference to the key in the entry.
- `fn into_key(self: Self) -> &'a  mut K` - Converts the entry into a mutable reference to the key in the entry
- `fn get(self: &Self) -> &V` - Gets a reference to the value in the entry.
- `fn into_mut(self: Self) -> &'a  mut V` - Converts the `OccupiedEntry` into a mutable reference to the value in the entry
- `fn get_mut(self: & mut Self) -> & mut V` - Gets a mutable reference to the value in the entry.
- `fn get_key_value(self: &Self) -> (&K, &V)` - Gets a reference to the key and value in the entry.
- `fn get_key_value_mut(self: & mut Self) -> (& mut K, & mut V)` - Gets a mutable reference to the key and value in the entry.
- `fn into_key_value(self: Self) -> (&'a  mut K, &'a  mut V)` - Converts the `OccupiedEntry` into a mutable reference to the key and value in the entry
- `fn insert(self: & mut Self, value: V) -> V` - Sets the value of the entry, and returns the entry's old value.
- `fn insert_key(self: & mut Self, key: K) -> K` - Sets the value of the entry, and returns the entry's old value.
- `fn remove(self: Self) -> V` - Takes the value out of the entry, and returns it.
- `fn remove_entry(self: Self) -> (K, V)` - Take the ownership of the key and value from the map.
- `fn replace_entry_with<F>(self: Self, f: F) -> RawEntryMut<'a, K, V, S, A>` - Provides shared access to the key and owned access to the value of

**Traits:** Send, Sync

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::raw_entry::RawVacantEntryMut

*Struct*

A view into a vacant entry in a `HashMap`.
It is part of the [`RawEntryMut`] enum.

[`RawEntryMut`]: enum.RawEntryMut.html

# Examples

```
use core::hash::{BuildHasher, Hash};
use hashbrown::hash_map::{HashMap, RawEntryMut, RawVacantEntryMut};

let mut map = HashMap::<&str, i32>::new();

fn compute_hash<K: Hash + ?Sized, S: BuildHasher>(hash_builder: &S, key: &K) -> u64 {
    use core::hash::Hasher;
    let mut state = hash_builder.build_hasher();
    key.hash(&mut state);
    state.finish()
}

let raw_v: RawVacantEntryMut<_, _, _> = match map.raw_entry_mut().from_key(&"a") {
    RawEntryMut::Vacant(view) => view,
    RawEntryMut::Occupied(_) => unreachable!(),
};
raw_v.insert("a", 10);
assert!(map[&"a"] == 10 && map.len() == 1);

// Nonexistent key (insert and update)
let hash = compute_hash(map.hasher(), &"b");
match map.raw_entry_mut().from_key_hashed_nocheck(hash, &"b") {
    RawEntryMut::Occupied(_) => unreachable!(),
    RawEntryMut::Vacant(view) => {
        let (k, value) = view.insert("b", 2);
        assert_eq!((*k, *value), ("b", 2));
        *value = 20;
    }
}
assert!(map[&"b"] == 20 && map.len() == 2);

let hash = compute_hash(map.hasher(), &"c");
match map.raw_entry_mut().from_hash(hash, |q| *q == "c") {
    RawEntryMut::Occupied(_) => unreachable!(),
    RawEntryMut::Vacant(view) => {
        assert_eq!(view.insert("c", 30), (&mut "c", &mut 30));
    }
}
assert!(map[&"c"] == 30 && map.len() == 3);
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Methods:**

- `fn insert(self: Self, key: K, value: V) -> (&'a  mut K, &'a  mut V)` - Sets the value of the entry with the `VacantEntry`'s key,
- `fn insert_hashed_nocheck(self: Self, hash: u64, key: K, value: V) -> (&'a  mut K, &'a  mut V)` - Sets the value of the entry with the `VacantEntry`'s key,
- `fn insert_with_hasher<H>(self: Self, hash: u64, key: K, value: V, hasher: H) -> (&'a  mut K, &'a  mut V)` - Set the value of an entry with a custom hasher function.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



