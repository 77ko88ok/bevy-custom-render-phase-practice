**hashbrown > table > HashTable**

# Module: table::HashTable

## Contents

**Functions**

- [`capacity`](#capacity) - Returns the number of elements the table can hold without reallocating.
- [`entry`](#entry) - Returns an `Entry` for an entry in the table with the given hash
- [`extract_if`](#extract_if) - Drains elements which are true under the given predicate,
- [`find_entry`](#find_entry) - Returns an `OccupiedEntry` for an entry in the table with the given hash
- [`get_bucket`](#get_bucket) - Gets a reference to an entry in the table at the given bucket index,
- [`get_bucket_entry`](#get_bucket_entry) - Returns an `OccupiedEntry` for the given bucket index in the table,
- [`get_bucket_mut`](#get_bucket_mut) - Gets a mutable reference to an entry in the table at the given bucket index,
- [`get_disjoint_mut`](#get_disjoint_mut) - Attempts to get mutable references to `N` values in the map at once.
- [`iter_buckets`](#iter_buckets) - An iterator producing the `usize` indices of all occupied buckets.
- [`iter_hash_buckets`](#iter_hash_buckets) - An iterator producing the `usize` indices of all buckets which may match a hash.
- [`retain`](#retain) - Retains only the elements specified by the predicate.
- [`try_reserve`](#try_reserve) - Tries to reserve capacity for at least `additional` more elements to be inserted

---

## hashbrown::table::HashTable::capacity

*Function*

Returns the number of elements the table can hold without reallocating.

# Examples

```
use hashbrown::HashTable;
let table: HashTable<i32> = HashTable::with_capacity(100);
assert!(table.capacity() >= 100);
```

```rust
fn capacity(self: &Self) -> usize
```



## hashbrown::table::HashTable::entry

*Function*

Returns an `Entry` for an entry in the table with the given hash
and which satisfies the equality function passed.

This can be used to remove the entry from the table, or insert a new
entry with the given hash if one doesn't already exist.

This method will call `eq` for all entries with the given hash, but may
also call it for entries with a different hash. `eq` should only return
true for the desired entry, at which point the search is stopped.

This method may grow the table in preparation for an insertion. Call
[`HashTable::find_entry`] if this is undesirable.

`hasher` is called if entries need to be moved or copied to a new table.
This must return the same hash value that each entry was inserted with.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::hash_table::Entry;
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
table.insert_unique(hasher(&1), (1, "a"), |val| hasher(&val.0));
if let Entry::Occupied(entry) = table.entry(hasher(&1), |val| val.0 == 1, |val| hasher(&val.0))
{
    entry.remove();
}
if let Entry::Vacant(entry) = table.entry(hasher(&2), |val| val.0 == 2, |val| hasher(&val.0)) {
    entry.insert((2, "b"));
}
assert_eq!(table.find(hasher(&1), |val| val.0 == 1), None);
assert_eq!(table.find(hasher(&2), |val| val.0 == 2), Some(&(2, "b")));
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn entry<impl FnMut(&T) -> bool, impl Fn(&T) -> u64>(self: & mut Self, hash: u64, eq: impl Trait, hasher: impl Trait) -> Entry<T, A>
```



## hashbrown::table::HashTable::extract_if

*Function*

Drains elements which are true under the given predicate,
and returns an iterator over the removed items.

In other words, move all elements `e` such that `f(&e)` returns `true` out
into another iterator.

If the returned `ExtractIf` is not exhausted, e.g. because it is dropped without iterating
or the iteration short-circuits, then the remaining elements will be retained.
Use [`retain()`] with a negated predicate if you do not need the returned iterator.

[`retain()`]: HashTable::retain

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
for x in 0..8 {
    table.insert_unique(hasher(&x), x, hasher);
}
let drained: Vec<i32> = table.extract_if(|&mut v| v % 2 == 0).collect();

let mut evens = drained.into_iter().collect::<Vec<_>>();
let mut odds = table.into_iter().collect::<Vec<_>>();
evens.sort();
odds.sort();

assert_eq!(evens, vec![0, 2, 4, 6]);
assert_eq!(odds, vec![1, 3, 5, 7]);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn extract_if<F>(self: & mut Self, f: F) -> ExtractIf<T, F, A>
```



## hashbrown::table::HashTable::find_entry

*Function*

Returns an `OccupiedEntry` for an entry in the table with the given hash
and which satisfies the equality function passed.

This can be used to remove the entry from the table. Call
[`HashTable::entry`] instead if you wish to insert an entry if the
lookup fails.

This method will call `eq` for all entries with the given hash, but may
also call it for entries with a different hash. `eq` should only return
true for the desired entry, at which point the search is stopped.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
table.insert_unique(hasher(&1), (1, "a"), |val| hasher(&val.0));
if let Ok(entry) = table.find_entry(hasher(&1), |val| val.0 == 1) {
    entry.remove();
}
assert_eq!(table.find(hasher(&1), |val| val.0 == 1), None);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn find_entry<impl FnMut(&T) -> bool>(self: & mut Self, hash: u64, eq: impl Trait) -> Result<OccupiedEntry<T, A>, AbsentEntry<T, A>>
```



## hashbrown::table::HashTable::get_bucket

*Function*

Gets a reference to an entry in the table at the given bucket index,
or `None` if it is unoccupied or out of bounds.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
table.insert_unique(hasher(&1), (1, 'a'), |val| hasher(&val.0));
table.insert_unique(hasher(&2), (2, 'b'), |val| hasher(&val.0));
table.insert_unique(hasher(&3), (3, 'c'), |val| hasher(&val.0));

let index = table.find_bucket_index(hasher(&2), |val| val.0 == 2).unwrap();
assert_eq!(table.get_bucket(index), Some(&(2, 'b')));
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn get_bucket(self: &Self, index: usize) -> Option<&T>
```



## hashbrown::table::HashTable::get_bucket_entry

*Function*

Returns an `OccupiedEntry` for the given bucket index in the table,
or `AbsentEntry` if it is unoccupied or out of bounds.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
table.insert_unique(hasher(&1), (1, 'a'), |val| hasher(&val.0));
table.insert_unique(hasher(&2), (2, 'b'), |val| hasher(&val.0));
table.insert_unique(hasher(&3), (3, 'c'), |val| hasher(&val.0));

let index = table.find_bucket_index(hasher(&2), |val| val.0 == 2).unwrap();

assert!(table.get_bucket_entry(usize::MAX).is_err());

let occupied_entry = table.get_bucket_entry(index).unwrap();
assert_eq!(occupied_entry.get(), &(2, 'b'));
assert_eq!(occupied_entry.remove().0, (2, 'b'));

assert!(table.find(hasher(&2), |val| val.0 == 2).is_none());
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn get_bucket_entry(self: & mut Self, index: usize) -> Result<OccupiedEntry<T, A>, AbsentEntry<T, A>>
```



## hashbrown::table::HashTable::get_bucket_mut

*Function*

Gets a mutable reference to an entry in the table at the given bucket index,
or `None` if it is unoccupied or out of bounds.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
table.insert_unique(hasher(&1), (1, 'a'), |val| hasher(&val.0));
table.insert_unique(hasher(&2), (2, 'b'), |val| hasher(&val.0));
table.insert_unique(hasher(&3), (3, 'c'), |val| hasher(&val.0));

let index = table.find_bucket_index(hasher(&2), |val| val.0 == 2).unwrap();
assert_eq!(table.get_bucket(index), Some(&(2, 'b')));
if let Some((_key, value)) = table.get_bucket_mut(index) {
    *value = 'B';
}
assert_eq!(table.get_bucket(index), Some(&(2, 'B')));
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn get_bucket_mut(self: & mut Self, index: usize) -> Option<& mut T>
```



## hashbrown::table::HashTable::get_disjoint_mut

*Function*

Attempts to get mutable references to `N` values in the map at once.

The `eq` argument should be a closure such that `eq(i, k)` returns true if `k` is equal to
the `i`th key to be looked up.

Returns an array of length `N` with the results of each query. For soundness, at most one
mutable reference will be returned to any value. `None` will be used if the key is missing.

# Panics

Panics if any keys are overlapping.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::hash_table::Entry;
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut libraries: HashTable<(&str, u32)> = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
for (k, v) in [
    ("Bodleian Library", 1602),
    ("Athenæum", 1807),
    ("Herzogin-Anna-Amalia-Bibliothek", 1691),
    ("Library of Congress", 1800),
] {
    libraries.insert_unique(hasher(&k), (k, v), |(k, _)| hasher(&k));
}

let keys = ["Athenæum", "Library of Congress"];
let got = libraries.get_disjoint_mut(keys.map(|k| hasher(&k)), |i, val| keys[i] == val.0);
assert_eq!(
    got,
    [Some(&mut ("Athenæum", 1807)), Some(&mut ("Library of Congress", 1800))],
);

// Missing keys result in None
let keys = ["Athenæum", "New York Public Library"];
let got = libraries.get_disjoint_mut(keys.map(|k| hasher(&k)), |i, val| keys[i] == val.0);
assert_eq!(got, [Some(&mut ("Athenæum", 1807)), None]);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```should_panic
# #[cfg(feature = "nightly")]
# fn test() {
# use hashbrown::{HashTable, DefaultHashBuilder};
# use std::hash::BuildHasher;

let mut libraries: HashTable<(&str, u32)> = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
for (k, v) in [
    ("Athenæum", 1807),
    ("Library of Congress", 1800),
] {
    libraries.insert_unique(hasher(&k), (k, v), |(k, _)| hasher(&k));
}

// Duplicate keys result in a panic!
let keys = ["Athenæum", "Athenæum"];
let got = libraries.get_disjoint_mut(keys.map(|k| hasher(&k)), |i, val| keys[i] == val.0);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test();
#     #[cfg(not(feature = "nightly"))]
#     panic!();
# }
```

```rust
fn get_disjoint_mut<const N, impl FnMut(usize, &T) -> bool>(self: & mut Self, hashes: [u64; N], eq: impl Trait) -> [Option<& mut T>; N]
```



## hashbrown::table::HashTable::iter_buckets

*Function*

An iterator producing the `usize` indices of all occupied buckets.

The order in which the iterator yields indices is unspecified
and may change in the future.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
table.insert_unique(hasher(&"a"), "a", hasher);
table.insert_unique(hasher(&"b"), "b", hasher);

// Will print in an arbitrary order.
for index in table.iter_buckets() {
    println!("{index}: {}", table.get_bucket(index).unwrap());
}
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn iter_buckets(self: &Self) -> IterBuckets<T>
```



## hashbrown::table::HashTable::iter_hash_buckets

*Function*

An iterator producing the `usize` indices of all buckets which may match a hash.

This iterator may return indices from the table that have a hash value
different than the one provided. You should always validate the returned
values before using them.

The order in which the iterator yields indices is unspecified
and may change in the future.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
table.insert_unique(hasher(&"a"), "a", hasher);
table.insert_unique(hasher(&"a"), "b", hasher);
table.insert_unique(hasher(&"b"), "c", hasher);

// Will print the indices with "a" and "b" (and possibly "c") in an arbitrary order.
for index in table.iter_hash_buckets(hasher(&"a")) {
    println!("{index}: {}", table.get_bucket(index).unwrap());
}
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn iter_hash_buckets(self: &Self, hash: u64) -> IterHashBuckets<T>
```



## hashbrown::table::HashTable::retain

*Function*

Retains only the elements specified by the predicate.

In other words, remove all elements `e` such that `f(&e)` returns `false`.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
for x in 1..=6 {
    table.insert_unique(hasher(&x), x, hasher);
}
table.retain(|&mut x| x % 2 == 0);
assert_eq!(table.len(), 3);
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn retain<impl FnMut(&mut T) -> bool>(self: & mut Self, f: impl Trait)
```



## hashbrown::table::HashTable::try_reserve

*Function*

Tries to reserve capacity for at least `additional` more elements to be inserted
in the given `HashTable`. The collection may reserve more space to avoid
frequent reallocations.

`hasher` is called if entries need to be moved or copied to a new table.
This must return the same hash value that each entry was inserted with.

# Errors

If the capacity overflows, or the allocator reports a failure, then an error
is returned.

# Examples

```
# #[cfg(feature = "nightly")]
# fn test() {
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

let mut table: HashTable<i32> = HashTable::new();
let hasher = DefaultHashBuilder::default();
let hasher = |val: &_| hasher.hash_one(val);
table
    .try_reserve(10, hasher)
    .expect("why is the test harness OOMing on 10 bytes?");
# }
# fn main() {
#     #[cfg(feature = "nightly")]
#     test()
# }
```

```rust
fn try_reserve<impl Fn(&T) -> u64>(self: & mut Self, additional: usize, hasher: impl Trait) -> Result<(), TryReserveError>
```



