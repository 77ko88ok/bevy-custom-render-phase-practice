**hashbrown > table**

# Module: table

## Contents

**Structs**

- [`AbsentEntry`](#absententry) - Type representing the absence of an entry, as returned by [`HashTable::find_entry`]
- [`Drain`](#drain) - A draining iterator over the items of a `HashTable`.
- [`ExtractIf`](#extractif) - A draining iterator over entries of a `HashTable` which don't satisfy the predicate `f`.
- [`HashTable`](#hashtable) - Low-level hash table with explicit hashing.
- [`IntoIter`](#intoiter) - An owning iterator over the entries of a `HashTable` in arbitrary order.
- [`Iter`](#iter) - An iterator over the entries of a `HashTable` in arbitrary order.
- [`IterBuckets`](#iterbuckets) - An iterator producing the `usize` indices of all occupied buckets,
- [`IterHash`](#iterhash) - An iterator over the entries of a `HashTable` that could match a given hash.
- [`IterHashBuckets`](#iterhashbuckets) - An iterator producing the `usize` indices of all buckets which may match a hash.
- [`IterHashMut`](#iterhashmut) - A mutable iterator over the entries of a `HashTable` that could match a given hash.
- [`IterMut`](#itermut) - A mutable iterator over the entries of a `HashTable` in arbitrary order.
- [`OccupiedEntry`](#occupiedentry) - A view into an occupied entry in a `HashTable`.
- [`VacantEntry`](#vacantentry) - A view into a vacant entry in a `HashTable`.

**Enums**

- [`Entry`](#entry) - A view into a single entry in a table, which may either be vacant or occupied.

---

## hashbrown::table::AbsentEntry

*Struct*

Type representing the absence of an entry, as returned by [`HashTable::find_entry`]
and [`HashTable::get_bucket_entry`].

This type only exists due to [limitations] in Rust's NLL borrow checker. In
the future, those methods will return an `Option<OccupiedEntry>` and this
type will be removed.

[limitations]: https://smallcultfollowing.com/babysteps/blog/2018/06/15/mir-based-borrow-check-nll-status-update/#polonius

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::hash_table::{AbsentEntry, Entry};
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table: HashTable<&str> = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);

let entry_v: AbsentEntry<_, _> = table.find_entry(hasher(&"a"), |&x| x == "a").unwrap_err();
entry_v
    .into_table()
    .insert_unique(hasher(&"a"), "a", hasher);
assert!(table.find(hasher(&"a"), |&x| x == "a").is_some() && table.len() == 1);

// Nonexistent key (insert)
match table.entry(hasher(&"b"), |&x| x == "b", hasher) {
    Entry::Vacant(view) => {
        view.insert("b");
    }
    Entry::Occupied(_) => unreachable!(),
}
assert!(table.find(hasher(&"b"), |&x| x == "b").is_some() && table.len() == 2);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

**Generic Parameters:**
- 'a
- T
- A

**Methods:**

- `fn into_table(self: Self) -> &'a  mut HashTable<T, A>` - Converts the `AbsentEntry` into a mutable reference to the underlying

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::table::Drain

*Struct*

A draining iterator over the items of a `HashTable`.

This `struct` is created by the [`drain`] method on [`HashTable`].
See its documentation for more.

[`HashTable`]: struct.HashTable.html
[`drain`]: struct.HashTable.html#method.drain

**Generic Parameters:**
- 'a
- T
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## hashbrown::table::Entry

*Enum*

A view into a single entry in a table, which may either be vacant or occupied.

This `enum` is constructed from the [`entry`] method on [`HashTable`].

[`HashTable`]: struct.HashTable.html
[`entry`]: struct.HashTable.html#method.entry

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::hash_table::{Entry, OccupiedEntry};
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
for x in ["a", "b", "c"] {
    table.insert_unique(hasher(&x), x, hasher);
}
assert_eq!(table.len(), 3);

// Existing value (insert)
let entry: Entry<_> = table.entry(hasher(&"a"), |&x| x == "a", hasher);
let _raw_o: OccupiedEntry<_, _> = entry.insert("a");
assert_eq!(table.len(), 3);
// Nonexistent value (insert)
table.entry(hasher(&"d"), |&x| x == "d", hasher).insert("d");

// Existing value (or_insert)
table
    .entry(hasher(&"b"), |&x| x == "b", hasher)
    .or_insert("b");
// Nonexistent value (or_insert)
table
    .entry(hasher(&"e"), |&x| x == "e", hasher)
    .or_insert("e");

println!("Our HashTable: {:?}", table);

let mut vec: Vec<_> = table.iter().copied().collect();
// The `Iter` iterator produces items in arbitrary order, so the
// items must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, ["a", "b", "c", "d", "e"]);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

**Generic Parameters:**
- 'a
- T
- A

**Variants:**
- `Occupied(OccupiedEntry<'a, T, A>)` - An occupied entry.
- `Vacant(VacantEntry<'a, T, A>)` - A vacant entry.

**Methods:**

- `fn insert(self: Self, value: T) -> OccupiedEntry<'a, T, A>` - Sets the value of the entry, replacing any existing value if there is
- `fn or_insert(self: Self, default: T) -> OccupiedEntry<'a, T, A>` - Ensures a value is in the entry by inserting if it was vacant.
- `fn or_insert_with<impl FnOnce() -> T>(self: Self, default: impl Trait) -> OccupiedEntry<'a, T, A>` - Ensures a value is in the entry by inserting the result of the default function if empty..
- `fn and_modify<impl FnOnce(&mut T)>(self: Self, f: impl Trait) -> Self` - Provides in-place mutable access to an occupied entry before any

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::table::ExtractIf

*Struct*

A draining iterator over entries of a `HashTable` which don't satisfy the predicate `f`.

This `struct` is created by [`HashTable::extract_if`]. See its
documentation for more.

**Generic Parameters:**
- 'a
- T
- F
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## hashbrown::table::HashTable

*Struct*

Low-level hash table with explicit hashing.

The primary use case for this type over [`HashMap`] or [`HashSet`] is to
support types that do not implement the [`Hash`] and [`Eq`] traits, but
instead require additional data not contained in the key itself to compute a
hash and compare two elements for equality.

Examples of when this can be useful include:
- An `IndexMap` implementation where indices into a `Vec` are stored as
  elements in a `HashTable<usize>`. Hashing and comparing the elements
  requires indexing the associated `Vec` to get the actual value referred to
  by the index.
- Avoiding re-computing a hash when it is already known.
- Mutating the key of an element in a way that doesn't affect its hash.

To achieve this, `HashTable` methods that search for an element in the table
require a hash value and equality function to be explicitly passed in as
arguments. The method will then iterate over the elements with the given
hash and call the equality function on each of them, until a match is found.

In most cases, a `HashTable` will not be exposed directly in an API. It will
instead be wrapped in a helper type which handles the work of calculating
hash values and comparing elements.

Due to its low-level nature, this type provides fewer guarantees than
[`HashMap`] and [`HashSet`]. Specifically, the API allows you to shoot
yourself in the foot by having multiple elements with identical keys in the
table. The table itself will still function correctly and lookups will
arbitrarily return one of the matching elements. However you should avoid
doing this because it changes the runtime of hash table operations from
`O(1)` to `O(k)` where `k` is the number of duplicate entries.

[`HashMap`]: super::HashMap
[`HashSet`]: super::HashSet
[`Eq`]: https://doc.rust-lang.org/std/cmp/trait.Eq.html
[`Hash`]: https://doc.rust-lang.org/std/hash/trait.Hash.html

**Generic Parameters:**
- T
- A

**Methods:**

- `fn new() -> Self` - Creates an empty `HashTable`.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `HashTable` with the specified capacity.
- `fn new_in(alloc: A) -> Self` - Creates an empty `HashTable` using the given allocator.
- `fn with_capacity_in(capacity: usize, alloc: A) -> Self` - Creates an empty `HashTable` with the specified capacity using the given allocator.
- `fn allocator(self: &Self) -> &A` - Returns a reference to the underlying allocator.
- `fn find<impl FnMut(&T) -> bool>(self: &Self, hash: u64, eq: impl Trait) -> Option<&T>` - Returns a reference to an entry in the table with the given hash and
- `fn find_mut<impl FnMut(&T) -> bool>(self: & mut Self, hash: u64, eq: impl Trait) -> Option<& mut T>` - Returns a mutable reference to an entry in the table with the given hash
- `fn find_entry<impl FnMut(&T) -> bool>(self: & mut Self, hash: u64, eq: impl Trait) -> Result<OccupiedEntry<T, A>, AbsentEntry<T, A>>` - Returns an `OccupiedEntry` for an entry in the table with the given hash
- `fn find_bucket_index<impl FnMut(&T) -> bool>(self: &Self, hash: u64, eq: impl Trait) -> Option<usize>` - Returns the bucket index in the table for an entry with the given hash
- `fn entry<impl FnMut(&T) -> bool, impl Fn(&T) -> u64>(self: & mut Self, hash: u64, eq: impl Trait, hasher: impl Trait) -> Entry<T, A>` - Returns an `Entry` for an entry in the table with the given hash
- `fn get_bucket_entry(self: & mut Self, index: usize) -> Result<OccupiedEntry<T, A>, AbsentEntry<T, A>>` - Returns an `OccupiedEntry` for the given bucket index in the table,
- `fn get_bucket_entry_unchecked(self: & mut Self, index: usize) -> OccupiedEntry<T, A>` - Returns an `OccupiedEntry` for the given bucket index in the table,
- `fn get_bucket(self: &Self, index: usize) -> Option<&T>` - Gets a reference to an entry in the table at the given bucket index,
- `fn get_bucket_unchecked(self: &Self, index: usize) -> &T` - Gets a reference to an entry in the table at the given bucket index,
- `fn get_bucket_mut(self: & mut Self, index: usize) -> Option<& mut T>` - Gets a mutable reference to an entry in the table at the given bucket index,
- `fn get_bucket_unchecked_mut(self: & mut Self, index: usize) -> & mut T` - Gets a mutable reference to an entry in the table at the given bucket index,
- `fn insert_unique<impl Fn(&T) -> u64>(self: & mut Self, hash: u64, value: T, hasher: impl Trait) -> OccupiedEntry<T, A>` - Inserts an element into the `HashTable` with the given hash value, but
- `fn clear(self: & mut Self)` - Clears the table, removing all values.
- `fn shrink_to_fit<impl Fn(&T) -> u64>(self: & mut Self, hasher: impl Trait)` - Shrinks the capacity of the table as much as possible. It will drop
- `fn shrink_to<impl Fn(&T) -> u64>(self: & mut Self, min_capacity: usize, hasher: impl Trait)` - Shrinks the capacity of the table with a lower limit. It will drop
- `fn reserve<impl Fn(&T) -> u64>(self: & mut Self, additional: usize, hasher: impl Trait)` - Reserves capacity for at least `additional` more elements to be inserted
- `fn try_reserve<impl Fn(&T) -> u64>(self: & mut Self, additional: usize, hasher: impl Trait) -> Result<(), TryReserveError>` - Tries to reserve capacity for at least `additional` more elements to be inserted
- `fn num_buckets(self: &Self) -> usize` - Returns the raw number of buckets allocated in the table.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the table can hold without reallocating.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the table.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the set contains no elements.
- `fn iter(self: &Self) -> Iter<T>` - An iterator visiting all elements in arbitrary order.
- `fn iter_mut(self: & mut Self) -> IterMut<T>` - An iterator visiting all elements in arbitrary order,
- `fn iter_buckets(self: &Self) -> IterBuckets<T>` - An iterator producing the `usize` indices of all occupied buckets.
- `fn iter_hash(self: &Self, hash: u64) -> IterHash<T>` - An iterator visiting all elements which may match a hash.
- `fn iter_hash_mut(self: & mut Self, hash: u64) -> IterHashMut<T>` - A mutable iterator visiting all elements which may match a hash.
- `fn iter_hash_buckets(self: &Self, hash: u64) -> IterHashBuckets<T>` - An iterator producing the `usize` indices of all buckets which may match a hash.
- `fn retain<impl FnMut(&mut T) -> bool>(self: & mut Self, f: impl Trait)` - Retains only the elements specified by the predicate.
- `fn drain(self: & mut Self) -> Drain<T, A>` - Clears the set, returning all elements in an iterator.
- `fn extract_if<F>(self: & mut Self, f: F) -> ExtractIf<T, F, A>` - Drains elements which are true under the given predicate,
- `fn get_disjoint_mut<const N, impl FnMut(usize, &T) -> bool>(self: & mut Self, hashes: [u64; N], eq: impl Trait) -> [Option<& mut T>; N]` - Attempts to get mutable references to `N` values in the map at once.
- `fn get_many_mut<const N, impl FnMut(usize, &T) -> bool>(self: & mut Self, hashes: [u64; N], eq: impl Trait) -> [Option<& mut T>; N]` - Attempts to get mutable references to `N` values in the map at once.
- `fn get_disjoint_unchecked_mut<const N, impl FnMut(usize, &T) -> bool>(self: & mut Self, hashes: [u64; N], eq: impl Trait) -> [Option<& mut T>; N]` - Attempts to get mutable references to `N` values in the map at once, without validating that
- `fn get_many_unchecked_mut<const N, impl FnMut(usize, &T) -> bool>(self: & mut Self, hashes: [u64; N], eq: impl Trait) -> [Option<& mut T>; N]` - Attempts to get mutable references to `N` values in the map at once, without validating that
- `fn allocation_size(self: &Self) -> usize` - Returns the total amount of memory allocated internally by the hash

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> IntoIter<T, A>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`



## hashbrown::table::IntoIter

*Struct*

An owning iterator over the entries of a `HashTable` in arbitrary order.
The iterator element type is `T`.

This `struct` is created by the [`into_iter`] method on [`HashTable`]
(provided by the [`IntoIterator`] trait). See its documentation for more.
The table cannot be used after calling that method.

[`into_iter`]: struct.HashTable.html#method.into_iter
[`HashTable`]: struct.HashTable.html
[`IntoIterator`]: https://doc.rust-lang.org/core/iter/trait.IntoIterator.html

**Generic Parameters:**
- T
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::table::Iter

*Struct*

An iterator over the entries of a `HashTable` in arbitrary order.
The iterator element type is `&'a T`.

This `struct` is created by the [`iter`] method on [`HashTable`]. See its
documentation for more.

[`iter`]: struct.HashTable.html#method.iter
[`HashTable`]: struct.HashTable.html

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Iter<'a, T>`



## hashbrown::table::IterBuckets

*Struct*

An iterator producing the `usize` indices of all occupied buckets,
within the range `0..table.num_buckets()`.

The order in which the iterator yields indices is unspecified
and may change in the future.

This `struct` is created by the [`HashTable::iter_buckets`] method. See its
documentation for more.

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<usize>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Default**
  - `fn default() -> Self`



## hashbrown::table::IterHash

*Struct*

An iterator over the entries of a `HashTable` that could match a given hash.
The iterator element type is `&'a T`.

This `struct` is created by the [`iter_hash`] method on [`HashTable`]. See its
documentation for more.

[`iter_hash`]: struct.HashTable.html#method.iter_hash
[`HashTable`]: struct.HashTable.html

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> IterHash<'a, T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::table::IterHashBuckets

*Struct*

An iterator producing the `usize` indices of all buckets which may match a hash.

This `struct` is created by the [`HashTable::iter_hash_buckets`] method. See its
documentation for more.

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## hashbrown::table::IterHashMut

*Struct*

A mutable iterator over the entries of a `HashTable` that could match a given hash.
The iterator element type is `&'a mut T`.

This `struct` is created by the [`iter_hash_mut`] method on [`HashTable`]. See its
documentation for more.

[`iter_hash_mut`]: struct.HashTable.html#method.iter_hash_mut
[`HashTable`]: struct.HashTable.html

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::table::IterMut

*Struct*

A mutable iterator over the entries of a `HashTable` in arbitrary order.
The iterator element type is `&'a mut T`.

This `struct` is created by the [`iter_mut`] method on [`HashTable`]. See its
documentation for more.

[`iter_mut`]: struct.HashTable.html#method.iter_mut
[`HashTable`]: struct.HashTable.html

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`



## hashbrown::table::OccupiedEntry

*Struct*

A view into an occupied entry in a `HashTable`.
It is part of the [`Entry`] enum.

[`Entry`]: enum.Entry.html

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::hash_table::{Entry, OccupiedEntry};
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
for x in ["a", "b", "c"] {
    table.insert_unique(hasher(&x), x, hasher);
}
assert_eq!(table.len(), 3);

let _entry_o: OccupiedEntry<_, _> = table.find_entry(hasher(&"a"), |&x| x == "a").unwrap();
assert_eq!(table.len(), 3);

// Existing key
match table.entry(hasher(&"a"), |&x| x == "a", hasher) {
    Entry::Vacant(_) => unreachable!(),
    Entry::Occupied(view) => {
        assert_eq!(view.get(), &"a");
    }
}

assert_eq!(table.len(), 3);

// Existing key (take)
match table.entry(hasher(&"c"), |&x| x == "c", hasher) {
    Entry::Vacant(_) => unreachable!(),
    Entry::Occupied(view) => {
        assert_eq!(view.remove().0, "c");
    }
}
assert_eq!(table.find(hasher(&"c"), |&x| x == "c"), None);
assert_eq!(table.len(), 2);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

**Generic Parameters:**
- 'a
- T
- A

**Methods:**

- `fn remove(self: Self) -> (T, VacantEntry<'a, T, A>)` - Takes the value out of the entry, and returns it along with a
- `fn get(self: &Self) -> &T` - Gets a reference to the value in the entry.
- `fn get_mut(self: & mut Self) -> & mut T` - Gets a mutable reference to the value in the entry.
- `fn into_mut(self: Self) -> &'a  mut T` - Converts the `OccupiedEntry` into a mutable reference to the value in the entry
- `fn into_table(self: Self) -> &'a  mut HashTable<T, A>` - Converts the `OccupiedEntry` into a mutable reference to the underlying
- `fn bucket_index(self: &Self) -> usize` - Returns the bucket index in the table for this entry.

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::table::VacantEntry

*Struct*

A view into a vacant entry in a `HashTable`.
It is part of the [`Entry`] enum.

[`Entry`]: enum.Entry.html

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::hash_table::{Entry, VacantEntry};
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table: HashTable<&str> = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);

let entry_v: VacantEntry<_, _> = match table.entry(hasher(&"a"), |&x| x == "a", hasher) {
    Entry::Vacant(view) => view,
    Entry::Occupied(_) => unreachable!(),
};
entry_v.insert("a");
assert!(table.find(hasher(&"a"), |&x| x == "a").is_some() && table.len() == 1);

// Nonexistent key (insert)
match table.entry(hasher(&"b"), |&x| x == "b", hasher) {
    Entry::Vacant(view) => {
        view.insert("b");
    }
    Entry::Occupied(_) => unreachable!(),
}
assert!(table.find(hasher(&"b"), |&x| x == "b").is_some() && table.len() == 2);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

**Generic Parameters:**
- 'a
- T
- A

**Methods:**

- `fn insert(self: Self, value: T) -> OccupiedEntry<'a, T, A>` - Inserts a new element into the table with the hash that was used to
- `fn into_table(self: Self) -> &'a  mut HashTable<T, A>` - Converts the `VacantEntry` into a mutable reference to the underlying

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



