**hashbrown > map**

# Module: map

## Contents

**Structs**

- [`Drain`](#drain) - A draining iterator over the entries of a `HashMap` in arbitrary
- [`ExtractIf`](#extractif) - A draining iterator over entries of a `HashMap` which don't satisfy the predicate
- [`HashMap`](#hashmap) - A hash map implemented with quadratic probing and SIMD lookup.
- [`IntoIter`](#intoiter) - An owning iterator over the entries of a `HashMap` in arbitrary order.
- [`IntoKeys`](#intokeys) - An owning iterator over the keys of a `HashMap` in arbitrary order.
- [`IntoValues`](#intovalues) - An owning iterator over the values of a `HashMap` in arbitrary order.
- [`Iter`](#iter) - An iterator over the entries of a `HashMap` in arbitrary order.
- [`IterMut`](#itermut) - A mutable iterator over the entries of a `HashMap` in arbitrary order.
- [`Keys`](#keys) - An iterator over the keys of a `HashMap` in arbitrary order.
- [`OccupiedEntry`](#occupiedentry) - A view into an occupied entry in a [`HashMap`].
- [`OccupiedError`](#occupiederror) - The error returned by [`try_insert`](HashMap::try_insert) when the key already exists.
- [`VacantEntry`](#vacantentry) - A view into a vacant entry in a `HashMap`.
- [`VacantEntryRef`](#vacantentryref) - A view into a vacant entry in a `HashMap`.
- [`Values`](#values) - An iterator over the values of a `HashMap` in arbitrary order.
- [`ValuesMut`](#valuesmut) - A mutable iterator over the values of a `HashMap` in arbitrary order.

**Enums**

- [`Entry`](#entry) - A view into a single entry in a map, which may either be vacant or occupied.
- [`EntryRef`](#entryref) - A view into a single entry in a map, which may either be vacant or occupied,

---

## hashbrown::map::Drain

*Struct*

A draining iterator over the entries of a `HashMap` in arbitrary
order. The iterator element type is `(K, V)`.

This `struct` is created by the [`drain`] method on [`HashMap`]. See its
documentation for more.

[`drain`]: struct.HashMap.html#method.drain
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let mut map: HashMap<_, _> = [(1, "a"), (2, "b"), (3, "c")].into();

let mut drain_iter = map.drain();
let mut vec = vec![drain_iter.next(), drain_iter.next(), drain_iter.next()];

// The `Drain` iterator produces items in arbitrary order, so the
// items must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [Some((1, "a")), Some((2, "b")), Some((3, "c"))]);

// It is fused iterator
assert_eq!(drain_iter.next(), None);
assert_eq!(drain_iter.next(), None);
```

**Generic Parameters:**
- 'a
- K
- V
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## hashbrown::map::Entry

*Enum*

A view into a single entry in a map, which may either be vacant or occupied.

This `enum` is constructed from the [`entry`] method on [`HashMap`].

[`HashMap`]: struct.HashMap.html
[`entry`]: struct.HashMap.html#method.entry

# Examples

```
use hashbrown::hash_map::{Entry, HashMap, OccupiedEntry};

let mut map = HashMap::new();
map.extend([("a", 10), ("b", 20), ("c", 30)]);
assert_eq!(map.len(), 3);

// Existing key (insert)
let entry: Entry<_, _, _> = map.entry("a");
let _raw_o: OccupiedEntry<_, _, _> = entry.insert(1);
assert_eq!(map.len(), 3);
// Nonexistent key (insert)
map.entry("d").insert(4);

// Existing key (or_insert)
let v = map.entry("b").or_insert(2);
assert_eq!(std::mem::replace(v, 2), 20);
// Nonexistent key (or_insert)
map.entry("e").or_insert(5);

// Existing key (or_insert_with)
let v = map.entry("c").or_insert_with(|| 3);
assert_eq!(std::mem::replace(v, 3), 30);
// Nonexistent key (or_insert_with)
map.entry("f").or_insert_with(|| 6);

println!("Our HashMap: {:?}", map);

let mut vec: Vec<_> = map.iter().map(|(&k, &v)| (k, v)).collect();
// The `Iter` iterator produces items in arbitrary order, so the
// items must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [("a", 1), ("b", 2), ("c", 3), ("d", 4), ("e", 5), ("f", 6)]);
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Variants:**
- `Occupied(OccupiedEntry<'a, K, V, S, A>)` - An occupied entry.
- `Vacant(VacantEntry<'a, K, V, S, A>)` - A vacant entry.

**Methods:**

- `fn insert(self: Self, value: V) -> OccupiedEntry<'a, K, V, S, A>` - Sets the value of the entry, and returns an `OccupiedEntry`.
- `fn or_insert(self: Self, default: V) -> &'a  mut V` - Ensures a value is in the entry by inserting the default if empty, and returns
- `fn or_insert_entry(self: Self, default: V) -> OccupiedEntry<'a, K, V, S, A>` - Ensures a value is in the entry by inserting the default if empty,
- `fn or_insert_with<F>(self: Self, default: F) -> &'a  mut V` - Ensures a value is in the entry by inserting the result of the default function if empty,
- `fn or_insert_with_key<F>(self: Self, default: F) -> &'a  mut V` - Ensures a value is in the entry by inserting, if empty, the result of the default function.
- `fn key(self: &Self) -> &K` - Returns a reference to this entry's key.
- `fn and_modify<F>(self: Self, f: F) -> Self` - Provides in-place mutable access to an occupied entry before any
- `fn and_replace_entry_with<F>(self: Self, f: F) -> Self` - Provides shared access to the key and owned access to the value of
- `fn or_default(self: Self) -> &'a  mut V` - Ensures a value is in the entry by inserting the default value if empty,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::map::EntryRef

*Enum*

A view into a single entry in a map, which may either be vacant or occupied,
with any borrowed form of the map's key type.


This `enum` is constructed from the [`entry_ref`] method on [`HashMap`].

[`Hash`] and [`Eq`] on the borrowed form of the map's key type *must* match those
for the key type. It also require that key may be constructed from the borrowed
form through the [`From`] trait.

[`HashMap`]: struct.HashMap.html
[`entry_ref`]: struct.HashMap.html#method.entry_ref
[`Eq`]: https://doc.rust-lang.org/std/cmp/trait.Eq.html
[`Hash`]: https://doc.rust-lang.org/std/hash/trait.Hash.html
[`From`]: https://doc.rust-lang.org/std/convert/trait.From.html

# Examples

```
use hashbrown::hash_map::{EntryRef, HashMap, OccupiedEntry};

let mut map = HashMap::new();
map.extend([("a".to_owned(), 10), ("b".into(), 20), ("c".into(), 30)]);
assert_eq!(map.len(), 3);

// Existing key (insert)
let key = String::from("a");
let entry: EntryRef<_, _, _, _> = map.entry_ref(&key);
let _raw_o: OccupiedEntry<_, _, _, _> = entry.insert(1);
assert_eq!(map.len(), 3);
// Nonexistent key (insert)
map.entry_ref("d").insert(4);

// Existing key (or_insert)
let v = map.entry_ref("b").or_insert(2);
assert_eq!(std::mem::replace(v, 2), 20);
// Nonexistent key (or_insert)
map.entry_ref("e").or_insert(5);

// Existing key (or_insert_with)
let v = map.entry_ref("c").or_insert_with(|| 3);
assert_eq!(std::mem::replace(v, 3), 30);
// Nonexistent key (or_insert_with)
map.entry_ref("f").or_insert_with(|| 6);

println!("Our HashMap: {:?}", map);

for (key, value) in ["a", "b", "c", "d", "e", "f"].into_iter().zip(1..=6) {
    assert_eq!(map[key], value)
}
assert_eq!(map.len(), 6);
```

**Generic Parameters:**
- 'a
- 'b
- K
- Q
- V
- S
- A

**Variants:**
- `Occupied(OccupiedEntry<'a, K, V, S, A>)` - An occupied entry.
- `Vacant(VacantEntryRef<'a, 'b, K, Q, V, S, A>)` - A vacant entry.

**Methods:**

- `fn insert(self: Self, value: V) -> OccupiedEntry<'a, K, V, S, A>` - Sets the value of the entry, and returns an `OccupiedEntry`.
- `fn or_insert(self: Self, default: V) -> &'a  mut V` - Ensures a value is in the entry by inserting the default if empty, and returns
- `fn or_insert_with<F>(self: Self, default: F) -> &'a  mut V` - Ensures a value is in the entry by inserting the result of the default function if empty,
- `fn or_insert_with_key<F>(self: Self, default: F) -> &'a  mut V` - Ensures a value is in the entry by inserting, if empty, the result of the default function.
- `fn key(self: &Self) -> &Q` - Returns a reference to this entry's key.
- `fn and_modify<F>(self: Self, f: F) -> Self` - Provides in-place mutable access to an occupied entry before any
- `fn or_default(self: Self) -> &'a  mut V` - Ensures a value is in the entry by inserting the default value if empty,
- `fn or_default_entry(self: Self) -> OccupiedEntry<'a, K, V, S, A>` - Ensures a value is in the entry by inserting the default value if empty,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::map::ExtractIf

*Struct*

A draining iterator over entries of a `HashMap` which don't satisfy the predicate
`f(&k, &mut v)` in arbitrary order. The iterator element type is `(K, V)`.

This `struct` is created by the [`extract_if`] method on [`HashMap`]. See its
documentation for more.

[`extract_if`]: struct.HashMap.html#method.extract_if
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let mut map: HashMap<i32, &str> = [(1, "a"), (2, "b"), (3, "c")].into();

let mut extract_if = map.extract_if(|k, _v| k % 2 != 0);
let mut vec = vec![extract_if.next(), extract_if.next()];

// The `ExtractIf` iterator produces items in arbitrary order, so the
// items must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [Some((1, "a")),Some((3, "c"))]);

// It is fused iterator
assert_eq!(extract_if.next(), None);
assert_eq!(extract_if.next(), None);
drop(extract_if);

assert_eq!(map.len(), 1);
```

**Generic Parameters:**
- 'a
- K
- V
- F
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## hashbrown::map::HashMap

*Struct*

A hash map implemented with quadratic probing and SIMD lookup.

The default hashing algorithm is currently [`foldhash`], though this is
subject to change at any point in the future. This hash function is very
fast for all types of keys, but this algorithm will typically *not* protect
against attacks such as HashDoS.

The hashing algorithm can be replaced on a per-`HashMap` basis using the
[`default`], [`with_hasher`], and [`with_capacity_and_hasher`] methods. Many
alternative algorithms are available on crates.io, such as the [`fnv`] crate.

It is required that the keys implement the [`Eq`] and [`Hash`] traits, although
this can frequently be achieved by using `#[derive(PartialEq, Eq, Hash)]`.
If you implement these yourself, it is important that the following
property holds:

```text
k1 == k2 -> hash(k1) == hash(k2)
```

In other words, if two keys are equal, their hashes must be equal.

It is a logic error for a key to be modified in such a way that the key's
hash, as determined by the [`Hash`] trait, or its equality, as determined by
the [`Eq`] trait, changes while it is in the map. This is normally only
possible through [`Cell`], [`RefCell`], global state, I/O, or unsafe code.

It is also a logic error for the [`Hash`] implementation of a key to panic.
This is generally only possible if the trait is implemented manually. If a
panic does occur then the contents of the `HashMap` may become corrupted and
some items may be dropped from the table.

# Examples

```
use hashbrown::HashMap;

// Type inference lets us omit an explicit type signature (which
// would be `HashMap<String, String>` in this example).
let mut book_reviews = HashMap::new();

// Review some books.
book_reviews.insert(
    "Adventures of Huckleberry Finn".to_string(),
    "My favorite book.".to_string(),
);
book_reviews.insert(
    "Grimms' Fairy Tales".to_string(),
    "Masterpiece.".to_string(),
);
book_reviews.insert(
    "Pride and Prejudice".to_string(),
    "Very enjoyable.".to_string(),
);
book_reviews.insert(
    "The Adventures of Sherlock Holmes".to_string(),
    "Eye lyked it alot.".to_string(),
);

// Check for a specific one.
// When collections store owned values (String), they can still be
// queried using references (&str).
if !book_reviews.contains_key("Les Misérables") {
    println!("We've got {} reviews, but Les Misérables ain't one.",
             book_reviews.len());
}

// oops, this review has a lot of spelling mistakes, let's delete it.
book_reviews.remove("The Adventures of Sherlock Holmes");

// Look up the values associated with some keys.
let to_find = ["Pride and Prejudice", "Alice's Adventure in Wonderland"];
for &book in &to_find {
    match book_reviews.get(book) {
        Some(review) => println!("{}: {}", book, review),
        None => println!("{} is unreviewed.", book)
    }
}

// Look up the value for a key (will panic if the key is not found).
println!("Review for Jane: {}", book_reviews["Pride and Prejudice"]);

// Iterate over everything.
for (book, review) in &book_reviews {
    println!("{}: \"{}\"", book, review);
}
```

`HashMap` also implements an [`Entry API`](#method.entry), which allows
for more complex methods of getting, setting, updating and removing keys and
their values:

```
use hashbrown::HashMap;

// type inference lets us omit an explicit type signature (which
// would be `HashMap<&str, u8>` in this example).
let mut player_stats = HashMap::new();

fn random_stat_buff() -> u8 {
    // could actually return some random value here - let's just return
    // some fixed value for now
    42
}

// insert a key only if it doesn't already exist
player_stats.entry("health").or_insert(100);

// insert a key using a function that provides a new value only if it
// doesn't already exist
player_stats.entry("defence").or_insert_with(random_stat_buff);

// update a key, guarding against the key possibly not being set
let stat = player_stats.entry("attack").or_insert(100);
*stat += random_stat_buff();
```

The easiest way to use `HashMap` with a custom key type is to derive [`Eq`] and [`Hash`].
We must also derive [`PartialEq`].

[`Eq`]: https://doc.rust-lang.org/std/cmp/trait.Eq.html
[`Hash`]: https://doc.rust-lang.org/std/hash/trait.Hash.html
[`PartialEq`]: https://doc.rust-lang.org/std/cmp/trait.PartialEq.html
[`RefCell`]: https://doc.rust-lang.org/std/cell/struct.RefCell.html
[`Cell`]: https://doc.rust-lang.org/std/cell/struct.Cell.html
[`default`]: #method.default
[`with_hasher`]: #method.with_hasher
[`with_capacity_and_hasher`]: #method.with_capacity_and_hasher
[`fnv`]: https://crates.io/crates/fnv
[`foldhash`]: https://crates.io/crates/foldhash

```
use hashbrown::HashMap;

#[derive(Hash, Eq, PartialEq, Debug)]
struct Viking {
    name: String,
    country: String,
}

impl Viking {
    /// Creates a new Viking.
    fn new(name: &str, country: &str) -> Viking {
        Viking { name: name.to_string(), country: country.to_string() }
    }
}

// Use a HashMap to store the vikings' health points.
let mut vikings = HashMap::new();

vikings.insert(Viking::new("Einar", "Norway"), 25);
vikings.insert(Viking::new("Olaf", "Denmark"), 24);
vikings.insert(Viking::new("Harald", "Iceland"), 12);

// Use derived implementation to print the status of the vikings.
for (viking, health) in &vikings {
    println!("{:?} has {} hp", viking, health);
}
```

A `HashMap` with fixed list of elements can be initialized from an array:

```
use hashbrown::HashMap;

let timber_resources: HashMap<&str, i32> = [("Norway", 100), ("Denmark", 50), ("Iceland", 10)]
    .into_iter().collect();
// use the values stored in map
```

**Generic Parameters:**
- K
- V
- S
- A

**Methods:**

- `fn raw_entry_mut(self: & mut Self) -> RawEntryBuilderMut<K, V, S, A>` - Creates a raw entry builder for the `HashMap`.
- `fn raw_entry(self: &Self) -> RawEntryBuilder<K, V, S, A>` - Creates a raw immutable entry builder for the `HashMap`.
- `fn allocator(self: &Self) -> &A` - Returns a reference to the underlying allocator.
- `fn with_hasher_in(hash_builder: S, alloc: A) -> Self` - Creates an empty `HashMap` which will use the given hash builder to hash
- `fn with_capacity_and_hasher_in(capacity: usize, hash_builder: S, alloc: A) -> Self` - Creates an empty `HashMap` with the specified capacity, using `hash_builder`
- `fn hasher(self: &Self) -> &S` - Returns a reference to the map's [`BuildHasher`].
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the map can hold without reallocating.
- `fn keys(self: &Self) -> Keys<K, V>` - An iterator visiting all keys in arbitrary order.
- `fn values(self: &Self) -> Values<K, V>` - An iterator visiting all values in arbitrary order.
- `fn values_mut(self: & mut Self) -> ValuesMut<K, V>` - An iterator visiting all values mutably in arbitrary order.
- `fn iter(self: &Self) -> Iter<K, V>` - An iterator visiting all key-value pairs in arbitrary order.
- `fn iter_mut(self: & mut Self) -> IterMut<K, V>` - An iterator visiting all key-value pairs in arbitrary order,
- `fn len(self: &Self) -> usize` - Returns the number of elements in the map.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the map contains no elements.
- `fn drain(self: & mut Self) -> Drain<K, V, A>` - Clears the map, returning all key-value pairs as an iterator. Keeps the
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate. Keeps the
- `fn extract_if<F>(self: & mut Self, f: F) -> ExtractIf<K, V, F, A>` - Drains elements which are true under the given predicate,
- `fn clear(self: & mut Self)` - Clears the map, removing all key-value pairs. Keeps the allocated memory
- `fn into_keys(self: Self) -> IntoKeys<K, V, A>` - Creates a consuming iterator visiting all the keys in arbitrary order.
- `fn into_values(self: Self) -> IntoValues<K, V, A>` - Creates a consuming iterator visiting all the values in arbitrary order.
- `fn with_hasher(hash_builder: S) -> Self` - Creates an empty `HashMap` which will use the given hash builder to hash
- `fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self` - Creates an empty `HashMap` with the specified capacity, using `hash_builder`
- `fn new_in(alloc: A) -> Self` - Creates an empty `HashMap` using the given allocator.
- `fn with_capacity_in(capacity: usize, alloc: A) -> Self` - Creates an empty `HashMap` with the specified capacity using the given allocator.
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more elements to be inserted
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Tries to reserve capacity for at least `additional` more elements to be inserted
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the map as much as possible. It will drop
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity of the map with a lower limit. It will drop
- `fn entry(self: & mut Self, key: K) -> Entry<K, V, S, A>` - Gets the given key's corresponding entry in the map for in-place manipulation.
- `fn entry_ref<'a, 'b, Q>(self: &'a  mut Self, key: &'b Q) -> EntryRef<'a, 'b, K, Q, V, S, A>` - Gets the given key's corresponding entry by reference in the map for in-place manipulation.
- `fn get<Q>(self: &Self, k: &Q) -> Option<&V>` - Returns a reference to the value corresponding to the key.
- `fn get_key_value<Q>(self: &Self, k: &Q) -> Option<(&K, &V)>` - Returns the key-value pair corresponding to the supplied key.
- `fn get_key_value_mut<Q>(self: & mut Self, k: &Q) -> Option<(&K, & mut V)>` - Returns the key-value pair corresponding to the supplied key, with a mutable reference to value.
- `fn contains_key<Q>(self: &Self, k: &Q) -> bool` - Returns `true` if the map contains a value for the specified key.
- `fn get_mut<Q>(self: & mut Self, k: &Q) -> Option<& mut V>` - Returns a mutable reference to the value corresponding to the key.
- `fn get_disjoint_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<& mut V>; N]` - Attempts to get mutable references to `N` values in the map at once.
- `fn get_many_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<& mut V>; N]` - Attempts to get mutable references to `N` values in the map at once.
- `fn get_disjoint_unchecked_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<& mut V>; N]` - Attempts to get mutable references to `N` values in the map at once, without validating that
- `fn get_many_unchecked_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<& mut V>; N]` - Attempts to get mutable references to `N` values in the map at once, without validating that
- `fn get_disjoint_key_value_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<(&K, & mut V)>; N]` - Attempts to get mutable references to `N` values in the map at once, with immutable
- `fn get_many_key_value_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<(&K, & mut V)>; N]` - Attempts to get mutable references to `N` values in the map at once, with immutable
- `fn get_disjoint_key_value_unchecked_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<(&K, & mut V)>; N]` - Attempts to get mutable references to `N` values in the map at once, with immutable
- `fn get_many_key_value_unchecked_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<(&K, & mut V)>; N]` - Attempts to get mutable references to `N` values in the map at once, with immutable
- `fn insert(self: & mut Self, k: K, v: V) -> Option<V>` - Inserts a key-value pair into the map.
- `fn insert_unique_unchecked(self: & mut Self, k: K, v: V) -> (&K, & mut V)` - Insert a key-value pair into the map without checking
- `fn try_insert(self: & mut Self, key: K, value: V) -> Result<& mut V, OccupiedError<K, V, S, A>>` - Tries to insert a key-value pair into the map, and returns
- `fn remove<Q>(self: & mut Self, k: &Q) -> Option<V>` - Removes a key from the map, returning the value at the key if the key
- `fn remove_entry<Q>(self: & mut Self, k: &Q) -> Option<(K, V)>` - Removes a key from the map, returning the stored key and value if the
- `fn allocation_size(self: &Self) -> usize` - Returns the total amount of memory allocated internally by the hash
- `fn new() -> Self` - Creates an empty `HashMap`.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `HashMap` with the specified capacity.

**Traits:** Eq

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> IntoIter<K, V, A>` - Creates a consuming iterator, that is, one that moves each key-value
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)` - Inserts all new key-values from the iterator to existing `HashMap<K, V, S, A>`.
- **Default**
  - `fn default() -> Self` - Creates an empty `HashMap<K, V, S, A>`, with the `Default` value for the hasher and allocator.
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **Index**
  - `fn index(self: &Self, key: &Q) -> &V` - Returns a reference to the value corresponding to the supplied key.
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **From**
  - `fn from(arr: [(K, V); N]) -> Self` - # Examples
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)` - Inserts all new key-values from the iterator to existing `HashMap<K, V, S, A>`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)` - Inserts all new key-values from the iterator to existing `HashMap<K, V, S, A>`.



## hashbrown::map::IntoIter

*Struct*

An owning iterator over the entries of a `HashMap` in arbitrary order.
The iterator element type is `(K, V)`.

This `struct` is created by the [`into_iter`] method on [`HashMap`]
(provided by the [`IntoIterator`] trait). See its documentation for more.
The map cannot be used after calling that method.

[`into_iter`]: struct.HashMap.html#method.into_iter
[`HashMap`]: struct.HashMap.html
[`IntoIterator`]: https://doc.rust-lang.org/core/iter/trait.IntoIterator.html

# Examples

```
use hashbrown::HashMap;

let map: HashMap<_, _> = [(1, "a"), (2, "b"), (3, "c")].into();

let mut iter = map.into_iter();
let mut vec = vec![iter.next(), iter.next(), iter.next()];

// The `IntoIter` iterator produces items in arbitrary order, so the
// items must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [Some((1, "a")), Some((2, "b")), Some((3, "c"))]);

// It is fused iterator
assert_eq!(iter.next(), None);
assert_eq!(iter.next(), None);
```

**Generic Parameters:**
- K
- V
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(K, V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## hashbrown::map::IntoKeys

*Struct*

An owning iterator over the keys of a `HashMap` in arbitrary order.
The iterator element type is `K`.

This `struct` is created by the [`into_keys`] method on [`HashMap`].
See its documentation for more.
The map cannot be used after calling that method.

[`into_keys`]: struct.HashMap.html#method.into_keys
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let map: HashMap<_, _> = [(1, "a"), (2, "b"), (3, "c")].into();

let mut keys = map.into_keys();
let mut vec = vec![keys.next(), keys.next(), keys.next()];

// The `IntoKeys` iterator produces keys in arbitrary order, so the
// keys must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [Some(1), Some(2), Some(3)]);

// It is fused iterator
assert_eq!(keys.next(), None);
assert_eq!(keys.next(), None);
```

**Generic Parameters:**
- K
- V
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<K>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## hashbrown::map::IntoValues

*Struct*

An owning iterator over the values of a `HashMap` in arbitrary order.
The iterator element type is `V`.

This `struct` is created by the [`into_values`] method on [`HashMap`].
See its documentation for more. The map cannot be used after calling that method.

[`into_values`]: struct.HashMap.html#method.into_values
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let map: HashMap<_, _> = [(1, "a"), (2, "b"), (3, "c")].into();

let mut values = map.into_values();
let mut vec = vec![values.next(), values.next(), values.next()];

// The `IntoValues` iterator produces values in arbitrary order, so
// the values must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [Some("a"), Some("b"), Some("c")]);

// It is fused iterator
assert_eq!(values.next(), None);
assert_eq!(values.next(), None);
```

**Generic Parameters:**
- K
- V
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::map::Iter

*Struct*

An iterator over the entries of a `HashMap` in arbitrary order.
The iterator element type is `(&'a K, &'a V)`.

This `struct` is created by the [`iter`] method on [`HashMap`]. See its
documentation for more.

[`iter`]: struct.HashMap.html#method.iter
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let map: HashMap<_, _> = [(1, "a"), (2, "b"), (3, "c")].into();

let mut iter = map.iter();
let mut vec = vec![iter.next(), iter.next(), iter.next()];

// The `Iter` iterator produces items in arbitrary order, so the
// items must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [Some((&1, &"a")), Some((&2, &"b")), Some((&3, &"c"))]);

// It is fused iterator
assert_eq!(iter.next(), None);
assert_eq!(iter.next(), None);
```

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(&'a K, &'a V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## hashbrown::map::IterMut

*Struct*

A mutable iterator over the entries of a `HashMap` in arbitrary order.
The iterator element type is `(&'a K, &'a mut V)`.

This `struct` is created by the [`iter_mut`] method on [`HashMap`]. See its
documentation for more.

[`iter_mut`]: struct.HashMap.html#method.iter_mut
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let mut map: HashMap<_, _> = [(1, "One".to_owned()), (2, "Two".into())].into();

let mut iter = map.iter_mut();
iter.next().map(|(_, v)| v.push_str(" Mississippi"));
iter.next().map(|(_, v)| v.push_str(" Mississippi"));

// It is fused iterator
assert_eq!(iter.next(), None);
assert_eq!(iter.next(), None);

assert_eq!(map.get(&1).unwrap(), &"One Mississippi".to_owned());
assert_eq!(map.get(&2).unwrap(), &"Two Mississippi".to_owned());
```

**Generic Parameters:**
- 'a
- K
- V

**Traits:** Send, FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(&'a K, &'a  mut V)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## hashbrown::map::Keys

*Struct*

An iterator over the keys of a `HashMap` in arbitrary order.
The iterator element type is `&'a K`.

This `struct` is created by the [`keys`] method on [`HashMap`]. See its
documentation for more.

[`keys`]: struct.HashMap.html#method.keys
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let map: HashMap<_, _> = [(1, "a"), (2, "b"), (3, "c")].into();

let mut keys = map.keys();
let mut vec = vec![keys.next(), keys.next(), keys.next()];

// The `Keys` iterator produces keys in arbitrary order, so the
// keys must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [Some(&1), Some(&2), Some(&3)]);

// It is fused iterator
assert_eq!(keys.next(), None);
assert_eq!(keys.next(), None);
```

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a K>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## hashbrown::map::OccupiedEntry

*Struct*

A view into an occupied entry in a [`HashMap`].
It is part of the [`Entry`] and [`EntryRef`] enums.

# Examples

```
use hashbrown::hash_map::{Entry, HashMap, OccupiedEntry};

let mut map = HashMap::new();
map.extend([("a", 10), ("b", 20), ("c", 30)]);

let _entry_o: OccupiedEntry<_, _, _> = map.entry("a").insert(100);
assert_eq!(map.len(), 3);

// Existing key (insert and update)
match map.entry("a") {
    Entry::Vacant(_) => unreachable!(),
    Entry::Occupied(mut view) => {
        assert_eq!(view.get(), &100);
        let v = view.get_mut();
        *v *= 10;
        assert_eq!(view.insert(1111), 1000);
    }
}

assert_eq!(map[&"a"], 1111);
assert_eq!(map.len(), 3);

// Existing key (take)
match map.entry("c") {
    Entry::Vacant(_) => unreachable!(),
    Entry::Occupied(view) => {
        assert_eq!(view.remove_entry(), ("c", 30));
    }
}
assert_eq!(map.get(&"c"), None);
assert_eq!(map.len(), 2);
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Methods:**

- `fn key(self: &Self) -> &K` - Gets a reference to the key in the entry.
- `fn remove_entry(self: Self) -> (K, V)` - Take the ownership of the key and value from the map.
- `fn get(self: &Self) -> &V` - Gets a reference to the value in the entry.
- `fn get_mut(self: & mut Self) -> & mut V` - Gets a mutable reference to the value in the entry.
- `fn into_mut(self: Self) -> &'a  mut V` - Converts the `OccupiedEntry` into a mutable reference to the value in the entry
- `fn insert(self: & mut Self, value: V) -> V` - Sets the value of the entry, and returns the entry's old value.
- `fn remove(self: Self) -> V` - Takes the value out of the entry, and returns it.
- `fn replace_entry_with<F>(self: Self, f: F) -> Entry<'a, K, V, S, A>` - Provides shared access to the key and owned access to the value of

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::map::OccupiedError

*Struct*

The error returned by [`try_insert`](HashMap::try_insert) when the key already exists.

Contains the occupied entry, and the value that was not inserted.

# Examples

```
use hashbrown::hash_map::{HashMap, OccupiedError};

let mut map: HashMap<_, _> = [("a", 10), ("b", 20)].into();

// try_insert method returns mutable reference to the value if keys are vacant,
// but if the map did have key present, nothing is updated, and the provided
// value is returned inside `Err(_)` variant
match map.try_insert("a", 100) {
    Err(OccupiedError { mut entry, value }) => {
        assert_eq!(entry.key(), &"a");
        assert_eq!(value, 100);
        assert_eq!(entry.insert(100), 10)
    }
    _ => unreachable!(),
}
assert_eq!(map[&"a"], 100);
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Fields:**
- `entry: OccupiedEntry<'a, K, V, S, A>` - The entry in the map that was already occupied.
- `value: V` - The value which was not inserted, because the entry was already occupied.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::map::VacantEntry

*Struct*

A view into a vacant entry in a `HashMap`.
It is part of the [`Entry`] enum.

[`Entry`]: enum.Entry.html

# Examples

```
use hashbrown::hash_map::{Entry, HashMap, VacantEntry};

let mut map = HashMap::<&str, i32>::new();

let entry_v: VacantEntry<_, _, _> = match map.entry("a") {
    Entry::Vacant(view) => view,
    Entry::Occupied(_) => unreachable!(),
};
entry_v.insert(10);
assert!(map[&"a"] == 10 && map.len() == 1);

// Nonexistent key (insert and update)
match map.entry("b") {
    Entry::Occupied(_) => unreachable!(),
    Entry::Vacant(view) => {
        let value = view.insert(2);
        assert_eq!(*value, 2);
        *value = 20;
    }
}
assert!(map[&"b"] == 20 && map.len() == 2);
```

**Generic Parameters:**
- 'a
- K
- V
- S
- A

**Methods:**

- `fn key(self: &Self) -> &K` - Gets a reference to the key that would be used when inserting a value
- `fn into_key(self: Self) -> K` - Take ownership of the key.
- `fn insert(self: Self, value: V) -> &'a  mut V` - Sets the value of the entry with the [`VacantEntry`]'s key,
- `fn insert_entry(self: Self, value: V) -> OccupiedEntry<'a, K, V, S, A>` - Sets the value of the entry with the [`VacantEntry`]'s key,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::map::VacantEntryRef

*Struct*

A view into a vacant entry in a `HashMap`.
It is part of the [`EntryRef`] enum.

[`EntryRef`]: enum.EntryRef.html

# Examples

```
use hashbrown::hash_map::{EntryRef, HashMap, VacantEntryRef};

let mut map = HashMap::<String, i32>::new();

let entry_v: VacantEntryRef<_, _, _, _> = match map.entry_ref("a") {
    EntryRef::Vacant(view) => view,
    EntryRef::Occupied(_) => unreachable!(),
};
entry_v.insert(10);
assert!(map["a"] == 10 && map.len() == 1);

// Nonexistent key (insert and update)
match map.entry_ref("b") {
    EntryRef::Occupied(_) => unreachable!(),
    EntryRef::Vacant(view) => {
        let value = view.insert(2);
        assert_eq!(*value, 2);
        *value = 20;
    }
}
assert!(map["b"] == 20 && map.len() == 2);
```

**Generic Parameters:**
- 'map
- 'key
- K
- Q
- V
- S
- A

**Methods:**

- `fn key(self: &Self) -> &'key Q` - Gets a reference to the key that would be used when inserting a value
- `fn insert(self: Self, value: V) -> &'map  mut V` - Sets the value of the entry with the `VacantEntryRef`'s key,
- `fn insert_with_key(self: Self, key: K, value: V) -> &'map  mut V` - Sets the key and value of the entry and returns a mutable reference to
- `fn insert_entry(self: Self, value: V) -> OccupiedEntry<'map, K, V, S, A>` - Sets the value of the entry with the [`VacantEntryRef`]'s key,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::map::Values

*Struct*

An iterator over the values of a `HashMap` in arbitrary order.
The iterator element type is `&'a V`.

This `struct` is created by the [`values`] method on [`HashMap`]. See its
documentation for more.

[`values`]: struct.HashMap.html#method.values
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let map: HashMap<_, _> = [(1, "a"), (2, "b"), (3, "c")].into();

let mut values = map.values();
let mut vec = vec![values.next(), values.next(), values.next()];

// The `Values` iterator produces values in arbitrary order, so the
// values must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, [Some(&"a"), Some(&"b"), Some(&"c")]);

// It is fused iterator
assert_eq!(values.next(), None);
assert_eq!(values.next(), None);
```

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## hashbrown::map::ValuesMut

*Struct*

A mutable iterator over the values of a `HashMap` in arbitrary order.
The iterator element type is `&'a mut V`.

This `struct` is created by the [`values_mut`] method on [`HashMap`]. See its
documentation for more.

[`values_mut`]: struct.HashMap.html#method.values_mut
[`HashMap`]: struct.HashMap.html

# Examples

```
use hashbrown::HashMap;

let mut map: HashMap<_, _> = [(1, "One".to_owned()), (2, "Two".into())].into();

let mut values = map.values_mut();
values.next().map(|v| v.push_str(" Mississippi"));
values.next().map(|v| v.push_str(" Mississippi"));

// It is fused iterator
assert_eq!(values.next(), None);
assert_eq!(values.next(), None);

assert_eq!(map.get(&1).unwrap(), &"One Mississippi".to_owned());
assert_eq!(map.get(&2).unwrap(), &"Two Mississippi".to_owned());
```

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a  mut V>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`



