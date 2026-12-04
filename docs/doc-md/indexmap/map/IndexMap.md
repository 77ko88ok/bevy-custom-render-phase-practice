**indexmap > map > IndexMap**

# Module: map::IndexMap

## Contents

**Functions**

- [`binary_search_by`](#binary_search_by) - Search over a sorted map with a comparator function.
- [`binary_search_by_key`](#binary_search_by_key) - Search over a sorted map with an extraction function.
- [`binary_search_keys`](#binary_search_keys) - Search over a sorted map for a key.
- [`drain`](#drain) - Clears the `IndexMap` in the given index range, returning those
- [`entry`](#entry) - Get the given key's corresponding entry in the map for insertion and/or
- [`extract_if`](#extract_if) - Creates an iterator which uses a closure to determine if an element should be removed,
- [`get`](#get) - Return a reference to the stored value for `key`, if it is present,
- [`get_disjoint_indices_mut`](#get_disjoint_indices_mut) - Get an array of `N` key-value pairs by `N` indices
- [`get_index_entry`](#get_index_entry) - Get an entry in the map by index for in-place manipulation.
- [`get_index_of`](#get_index_of) - Return the item index for `key`, if it is present, else `None`.
- [`insert`](#insert) - Insert a key-value pair in the map.
- [`insert_before`](#insert_before) - Insert a key-value pair in the map before the entry at the given index, or at the end.
- [`insert_full`](#insert_full) - Insert a key-value pair in the map, and get their index.
- [`into_keys`](#into_keys) - Return an owning iterator over the keys of the map, in their order
- [`into_values`](#into_values) - Return an owning iterator over the values of the map, in their order
- [`iter`](#iter) - Return an iterator over the key-value pairs of the map, in their order
- [`iter_mut`](#iter_mut) - Return an iterator over the key-value pairs of the map, in their order
- [`keys`](#keys) - Return an iterator over the keys of the map, in their order
- [`move_index`](#move_index) - Moves the position of a key-value pair from one index to another
- [`new`](#new) - Create a new map. (Does not allocate.)
- [`pop`](#pop) - Remove the last key-value pair
- [`remove`](#remove) - Remove the key-value pair equivalent to `key` and return
- [`retain`](#retain) - Scan through each key-value pair in the map and keep those where the
- [`shift_insert`](#shift_insert) - Insert a key-value pair in the map at the given index.
- [`shift_remove`](#shift_remove) - Remove the key-value pair equivalent to `key` and return
- [`shift_remove_entry`](#shift_remove_entry) - Remove and return the key-value pair equivalent to `key`.
- [`sort_by`](#sort_by) - Sort the map's key-value pairs in place using the comparison
- [`sort_keys`](#sort_keys) - Sort the map's key-value pairs by the default ordering of the keys.
- [`sort_unstable_by`](#sort_unstable_by) - Sort the map's key-value pairs in place using the comparison function `cmp`, but
- [`sort_unstable_keys`](#sort_unstable_keys) - Sort the map's key-value pairs by the default ordering of the keys, but
- [`splice`](#splice) - Creates a splicing iterator that replaces the specified range in the map
- [`swap_indices`](#swap_indices) - Swaps the position of two key-value pairs in the map.
- [`swap_remove`](#swap_remove) - Remove the key-value pair equivalent to `key` and return
- [`swap_remove_entry`](#swap_remove_entry) - Remove and return the key-value pair equivalent to `key`.
- [`try_reserve`](#try_reserve) - Try to reserve capacity for `additional` more key-value pairs.
- [`values`](#values) - Return an iterator over the values of the map, in their order
- [`values_mut`](#values_mut) - Return an iterator over mutable references to the values of the map,
- [`with_capacity`](#with_capacity) - Create a new map with capacity for `n` key-value pairs. (Does not
- [`with_capacity_and_hasher`](#with_capacity_and_hasher) - Create a new map with capacity for `n` key-value pairs. (Does not
- [`with_hasher`](#with_hasher) - Create a new map with `hash_builder`.

---

## indexmap::map::IndexMap::binary_search_by

*Function*

Search over a sorted map with a comparator function.

Returns the position where that value is present, or the position where it can be inserted
to maintain the sort. See [`slice::binary_search_by`] for more details.

Computes in **O(log(n))** time.

```rust
fn binary_search_by<'a, F>(self: &'a Self, f: F) -> Result<usize, usize>
```



## indexmap::map::IndexMap::binary_search_by_key

*Function*

Search over a sorted map with an extraction function.

Returns the position where that value is present, or the position where it can be inserted
to maintain the sort. See [`slice::binary_search_by_key`] for more details.

Computes in **O(log(n))** time.

```rust
fn binary_search_by_key<'a, B, F>(self: &'a Self, b: &B, f: F) -> Result<usize, usize>
```



## indexmap::map::IndexMap::binary_search_keys

*Function*

Search over a sorted map for a key.

Returns the position where that key is present, or the position where it can be inserted to
maintain the sort. See [`slice::binary_search`] for more details.

Computes in **O(log(n))** time, which is notably less scalable than looking the key up
using [`get_index_of`][IndexMap::get_index_of], but this can also position missing keys.

```rust
fn binary_search_keys(self: &Self, x: &K) -> Result<usize, usize>
```



## indexmap::map::IndexMap::drain

*Function*

Clears the `IndexMap` in the given index range, returning those
key-value pairs as a drain iterator.

The range may be any type that implements [`RangeBounds<usize>`],
including all of the `std::ops::Range*` types, or even a tuple pair of
`Bound` start and end values. To drain the map entirely, use `RangeFull`
like `map.drain(..)`.

This shifts down all entries following the drained range to fill the
gap, and keeps the allocated memory for reuse.

***Panics*** if the starting point is greater than the end point or if
the end point is greater than the length of the map.

```rust
fn drain<R>(self: & mut Self, range: R) -> Drain<K, V>
```



## indexmap::map::IndexMap::entry

*Function*

Get the given key's corresponding entry in the map for insertion and/or
in-place manipulation.

Computes in **O(1)** time (amortized average).

```rust
fn entry(self: & mut Self, key: K) -> Entry<K, V>
```



## indexmap::map::IndexMap::extract_if

*Function*

Creates an iterator which uses a closure to determine if an element should be removed,
for all elements in the given range.

If the closure returns true, the element is removed from the map and yielded.
If the closure returns false, or panics, the element remains in the map and will not be
yielded.

Note that `extract_if` lets you mutate every value in the filter closure, regardless of
whether you choose to keep or remove it.

The range may be any type that implements [`RangeBounds<usize>`],
including all of the `std::ops::Range*` types, or even a tuple pair of
`Bound` start and end values. To check the entire map, use `RangeFull`
like `map.extract_if(.., predicate)`.

If the returned `ExtractIf` is not exhausted, e.g. because it is dropped without iterating
or the iteration short-circuits, then the remaining elements will be retained.
Use [`retain`] with a negated predicate if you do not need the returned iterator.

[`retain`]: IndexMap::retain

***Panics*** if the starting point is greater than the end point or if
the end point is greater than the length of the map.

# Examples

Splitting a map into even and odd keys, reusing the original map:

```
use indexmap::IndexMap;

let mut map: IndexMap<i32, i32> = (0..8).map(|x| (x, x)).collect();
let extracted: IndexMap<i32, i32> = map.extract_if(.., |k, _v| k % 2 == 0).collect();

let evens = extracted.keys().copied().collect::<Vec<_>>();
let odds = map.keys().copied().collect::<Vec<_>>();

assert_eq!(evens, vec![0, 2, 4, 6]);
assert_eq!(odds, vec![1, 3, 5, 7]);
```

```rust
fn extract_if<F, R>(self: & mut Self, range: R, pred: F) -> ExtractIf<K, V, F>
```



## indexmap::map::IndexMap::get

*Function*

Return a reference to the stored value for `key`, if it is present,
else `None`.

Computes in **O(1)** time (average).

```rust
fn get<Q>(self: &Self, key: &Q) -> Option<&V>
```



## indexmap::map::IndexMap::get_disjoint_indices_mut

*Function*

Get an array of `N` key-value pairs by `N` indices

Valid indices are *0 <= index < self.len()* and each index needs to be unique.

# Examples

```
let mut map = indexmap::IndexMap::from([(1, 'a'), (3, 'b'), (2, 'c')]);
assert_eq!(map.get_disjoint_indices_mut([2, 0]), Ok([(&2, &mut 'c'), (&1, &mut 'a')]));
```

```rust
fn get_disjoint_indices_mut<const N>(self: & mut Self, indices: [usize; N]) -> Result<[(&K, & mut V); N], GetDisjointMutError>
```



## indexmap::map::IndexMap::get_index_entry

*Function*

Get an entry in the map by index for in-place manipulation.

Valid indices are `0 <= index < self.len()`.

Computes in **O(1)** time.

```rust
fn get_index_entry(self: & mut Self, index: usize) -> Option<IndexedEntry<K, V>>
```



## indexmap::map::IndexMap::get_index_of

*Function*

Return the item index for `key`, if it is present, else `None`.

Computes in **O(1)** time (average).

```rust
fn get_index_of<Q>(self: &Self, key: &Q) -> Option<usize>
```



## indexmap::map::IndexMap::insert

*Function*

Insert a key-value pair in the map.

If an equivalent key already exists in the map: the key remains and
retains in its place in the order, its corresponding value is updated
with `value`, and the older value is returned inside `Some(_)`.

If no equivalent key existed in the map: the new key-value pair is
inserted, last in order, and `None` is returned.

Computes in **O(1)** time (amortized average).

See also [`entry`][Self::entry] if you want to insert *or* modify,
or [`insert_full`][Self::insert_full] if you need to get the index of
the corresponding key-value pair.

```rust
fn insert(self: & mut Self, key: K, value: V) -> Option<V>
```



## indexmap::map::IndexMap::insert_before

*Function*

Insert a key-value pair in the map before the entry at the given index, or at the end.

If an equivalent key already exists in the map: the key remains and
is moved to the new position in the map, its corresponding value is updated
with `value`, and the older value is returned inside `Some(_)`. The returned index
will either be the given index or one less, depending on how the entry moved.
(See [`shift_insert`](Self::shift_insert) for different behavior here.)

If no equivalent key existed in the map: the new key-value pair is
inserted exactly at the given index, and `None` is returned.

***Panics*** if `index` is out of bounds.
Valid indices are `0..=map.len()` (inclusive).

Computes in **O(n)** time (average).

See also [`entry`][Self::entry] if you want to insert *or* modify,
perhaps only using the index for new entries with [`VacantEntry::shift_insert`].

# Examples

```
use indexmap::IndexMap;
let mut map: IndexMap<char, ()> = ('a'..='z').map(|c| (c, ())).collect();

// The new key '*' goes exactly at the given index.
assert_eq!(map.get_index_of(&'*'), None);
assert_eq!(map.insert_before(10, '*', ()), (10, None));
assert_eq!(map.get_index_of(&'*'), Some(10));

// Moving the key 'a' up will shift others down, so this moves *before* 10 to index 9.
assert_eq!(map.insert_before(10, 'a', ()), (9, Some(())));
assert_eq!(map.get_index_of(&'a'), Some(9));
assert_eq!(map.get_index_of(&'*'), Some(10));

// Moving the key 'z' down will shift others up, so this moves to exactly 10.
assert_eq!(map.insert_before(10, 'z', ()), (10, Some(())));
assert_eq!(map.get_index_of(&'z'), Some(10));
assert_eq!(map.get_index_of(&'*'), Some(11));

// Moving or inserting before the endpoint is also valid.
assert_eq!(map.len(), 27);
assert_eq!(map.insert_before(map.len(), '*', ()), (26, Some(())));
assert_eq!(map.get_index_of(&'*'), Some(26));
assert_eq!(map.insert_before(map.len(), '+', ()), (27, None));
assert_eq!(map.get_index_of(&'+'), Some(27));
assert_eq!(map.len(), 28);
```

```rust
fn insert_before(self: & mut Self, index: usize, key: K, value: V) -> (usize, Option<V>)
```



## indexmap::map::IndexMap::insert_full

*Function*

Insert a key-value pair in the map, and get their index.

If an equivalent key already exists in the map: the key remains and
retains in its place in the order, its corresponding value is updated
with `value`, and the older value is returned inside `(index, Some(_))`.

If no equivalent key existed in the map: the new key-value pair is
inserted, last in order, and `(index, None)` is returned.

Computes in **O(1)** time (amortized average).

See also [`entry`][Self::entry] if you want to insert *or* modify.

```rust
fn insert_full(self: & mut Self, key: K, value: V) -> (usize, Option<V>)
```



## indexmap::map::IndexMap::into_keys

*Function*

Return an owning iterator over the keys of the map, in their order

```rust
fn into_keys(self: Self) -> IntoKeys<K, V>
```



## indexmap::map::IndexMap::into_values

*Function*

Return an owning iterator over the values of the map, in their order

```rust
fn into_values(self: Self) -> IntoValues<K, V>
```



## indexmap::map::IndexMap::iter

*Function*

Return an iterator over the key-value pairs of the map, in their order

```rust
fn iter(self: &Self) -> Iter<K, V>
```



## indexmap::map::IndexMap::iter_mut

*Function*

Return an iterator over the key-value pairs of the map, in their order

```rust
fn iter_mut(self: & mut Self) -> IterMut<K, V>
```



## indexmap::map::IndexMap::keys

*Function*

Return an iterator over the keys of the map, in their order

```rust
fn keys(self: &Self) -> Keys<K, V>
```



## indexmap::map::IndexMap::move_index

*Function*

Moves the position of a key-value pair from one index to another
by shifting all other pairs in-between.

* If `from < to`, the other pairs will shift down while the targeted pair moves up.
* If `from > to`, the other pairs will shift up while the targeted pair moves down.

***Panics*** if `from` or `to` are out of bounds.

Computes in **O(n)** time (average).

```rust
fn move_index(self: & mut Self, from: usize, to: usize)
```



## indexmap::map::IndexMap::new

*Function*

Create a new map. (Does not allocate.)

```rust
fn new() -> Self
```



## indexmap::map::IndexMap::pop

*Function*

Remove the last key-value pair

This preserves the order of the remaining elements.

Computes in **O(1)** time (average).

```rust
fn pop(self: & mut Self) -> Option<(K, V)>
```



## indexmap::map::IndexMap::remove

*Function*

Remove the key-value pair equivalent to `key` and return
its value.

**NOTE:** This is equivalent to [`.swap_remove(key)`][Self::swap_remove], replacing this
entry's position with the last element, and it is deprecated in favor of calling that
explicitly. If you need to preserve the relative order of the keys in the map, use
[`.shift_remove(key)`][Self::shift_remove] instead.

```rust
fn remove<Q>(self: & mut Self, key: &Q) -> Option<V>
```



## indexmap::map::IndexMap::retain

*Function*

Scan through each key-value pair in the map and keep those where the
closure `keep` returns `true`.

The elements are visited in order, and remaining elements keep their
order.

Computes in **O(n)** time (average).

```rust
fn retain<F>(self: & mut Self, keep: F)
```



## indexmap::map::IndexMap::shift_insert

*Function*

Insert a key-value pair in the map at the given index.

If an equivalent key already exists in the map: the key remains and
is moved to the given index in the map, its corresponding value is updated
with `value`, and the older value is returned inside `Some(_)`.
Note that existing entries **cannot** be moved to `index == map.len()`!
(See [`insert_before`](Self::insert_before) for different behavior here.)

If no equivalent key existed in the map: the new key-value pair is
inserted at the given index, and `None` is returned.

***Panics*** if `index` is out of bounds.
Valid indices are `0..map.len()` (exclusive) when moving an existing entry, or
`0..=map.len()` (inclusive) when inserting a new key.

Computes in **O(n)** time (average).

See also [`entry`][Self::entry] if you want to insert *or* modify,
perhaps only using the index for new entries with [`VacantEntry::shift_insert`].

# Examples

```
use indexmap::IndexMap;
let mut map: IndexMap<char, ()> = ('a'..='z').map(|c| (c, ())).collect();

// The new key '*' goes exactly at the given index.
assert_eq!(map.get_index_of(&'*'), None);
assert_eq!(map.shift_insert(10, '*', ()), None);
assert_eq!(map.get_index_of(&'*'), Some(10));

// Moving the key 'a' up to 10 will shift others down, including the '*' that was at 10.
assert_eq!(map.shift_insert(10, 'a', ()), Some(()));
assert_eq!(map.get_index_of(&'a'), Some(10));
assert_eq!(map.get_index_of(&'*'), Some(9));

// Moving the key 'z' down to 9 will shift others up, including the '*' that was at 9.
assert_eq!(map.shift_insert(9, 'z', ()), Some(()));
assert_eq!(map.get_index_of(&'z'), Some(9));
assert_eq!(map.get_index_of(&'*'), Some(10));

// Existing keys can move to len-1 at most, but new keys can insert at the endpoint.
assert_eq!(map.len(), 27);
assert_eq!(map.shift_insert(map.len() - 1, '*', ()), Some(()));
assert_eq!(map.get_index_of(&'*'), Some(26));
assert_eq!(map.shift_insert(map.len(), '+', ()), None);
assert_eq!(map.get_index_of(&'+'), Some(27));
assert_eq!(map.len(), 28);
```

```should_panic
use indexmap::IndexMap;
let mut map: IndexMap<char, ()> = ('a'..='z').map(|c| (c, ())).collect();

// This is an invalid index for moving an existing key!
map.shift_insert(map.len(), 'a', ());
```

```rust
fn shift_insert(self: & mut Self, index: usize, key: K, value: V) -> Option<V>
```



## indexmap::map::IndexMap::shift_remove

*Function*

Remove the key-value pair equivalent to `key` and return
its value.

Like [`Vec::remove`], the pair is removed by shifting all of the
elements that follow it, preserving their relative order.
**This perturbs the index of all of those elements!**

Return `None` if `key` is not in map.

Computes in **O(n)** time (average).

```rust
fn shift_remove<Q>(self: & mut Self, key: &Q) -> Option<V>
```



## indexmap::map::IndexMap::shift_remove_entry

*Function*

Remove and return the key-value pair equivalent to `key`.

Like [`Vec::remove`], the pair is removed by shifting all of the
elements that follow it, preserving their relative order.
**This perturbs the index of all of those elements!**

Return `None` if `key` is not in map.

Computes in **O(n)** time (average).

```rust
fn shift_remove_entry<Q>(self: & mut Self, key: &Q) -> Option<(K, V)>
```



## indexmap::map::IndexMap::sort_by

*Function*

Sort the map's key-value pairs in place using the comparison
function `cmp`.

The comparison function receives two key and value pairs to compare (you
can sort by keys or values or their combination as needed).

Computes in **O(n log n + c)** time and **O(n)** space where *n* is
the length of the map and *c* the capacity. The sort is stable.

```rust
fn sort_by<F>(self: & mut Self, cmp: F)
```



## indexmap::map::IndexMap::sort_keys

*Function*

Sort the map's key-value pairs by the default ordering of the keys.

This is a stable sort -- but equivalent keys should not normally coexist in
a map at all, so [`sort_unstable_keys`][Self::sort_unstable_keys] is preferred
because it is generally faster and doesn't allocate auxiliary memory.

See [`sort_by`](Self::sort_by) for details.

```rust
fn sort_keys(self: & mut Self)
```



## indexmap::map::IndexMap::sort_unstable_by

*Function*

Sort the map's key-value pairs in place using the comparison function `cmp`, but
may not preserve the order of equal elements.

The comparison function receives two key and value pairs to compare (you
can sort by keys or values or their combination as needed).

Computes in **O(n log n + c)** time where *n* is
the length of the map and *c* is the capacity. The sort is unstable.

```rust
fn sort_unstable_by<F>(self: & mut Self, cmp: F)
```



## indexmap::map::IndexMap::sort_unstable_keys

*Function*

Sort the map's key-value pairs by the default ordering of the keys, but
may not preserve the order of equal elements.

See [`sort_unstable_by`](Self::sort_unstable_by) for details.

```rust
fn sort_unstable_keys(self: & mut Self)
```



## indexmap::map::IndexMap::splice

*Function*

Creates a splicing iterator that replaces the specified range in the map
with the given `replace_with` key-value iterator and yields the removed
items. `replace_with` does not need to be the same length as `range`.

The `range` is removed even if the iterator is not consumed until the
end. It is unspecified how many elements are removed from the map if the
`Splice` value is leaked.

The input iterator `replace_with` is only consumed when the `Splice`
value is dropped. If a key from the iterator matches an existing entry
in the map (outside of `range`), then the value will be updated in that
position. Otherwise, the new key-value pair will be inserted in the
replaced `range`.

***Panics*** if the starting point is greater than the end point or if
the end point is greater than the length of the map.

# Examples

```
use indexmap::IndexMap;

let mut map = IndexMap::from([(0, '_'), (1, 'a'), (2, 'b'), (3, 'c'), (4, 'd')]);
let new = [(5, 'E'), (4, 'D'), (3, 'C'), (2, 'B'), (1, 'A')];
let removed: Vec<_> = map.splice(2..4, new).collect();

// 1 and 4 got new values, while 5, 3, and 2 were newly inserted.
assert!(map.into_iter().eq([(0, '_'), (1, 'A'), (5, 'E'), (3, 'C'), (2, 'B'), (4, 'D')]));
assert_eq!(removed, &[(2, 'b'), (3, 'c')]);
```

```rust
fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<<I as >::IntoIter, K, V, S>
```



## indexmap::map::IndexMap::swap_indices

*Function*

Swaps the position of two key-value pairs in the map.

***Panics*** if `a` or `b` are out of bounds.

Computes in **O(1)** time (average).

```rust
fn swap_indices(self: & mut Self, a: usize, b: usize)
```



## indexmap::map::IndexMap::swap_remove

*Function*

Remove the key-value pair equivalent to `key` and return
its value.

Like [`Vec::swap_remove`], the pair is removed by swapping it with the
last element of the map and popping it off. **This perturbs
the position of what used to be the last element!**

Return `None` if `key` is not in map.

Computes in **O(1)** time (average).

```rust
fn swap_remove<Q>(self: & mut Self, key: &Q) -> Option<V>
```



## indexmap::map::IndexMap::swap_remove_entry

*Function*

Remove and return the key-value pair equivalent to `key`.

Like [`Vec::swap_remove`], the pair is removed by swapping it with the
last element of the map and popping it off. **This perturbs
the position of what used to be the last element!**

Return `None` if `key` is not in map.

Computes in **O(1)** time (average).

```rust
fn swap_remove_entry<Q>(self: & mut Self, key: &Q) -> Option<(K, V)>
```



## indexmap::map::IndexMap::try_reserve

*Function*

Try to reserve capacity for `additional` more key-value pairs.

Computes in **O(n)** time.

```rust
fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>
```



## indexmap::map::IndexMap::values

*Function*

Return an iterator over the values of the map, in their order

```rust
fn values(self: &Self) -> Values<K, V>
```



## indexmap::map::IndexMap::values_mut

*Function*

Return an iterator over mutable references to the values of the map,
in their order

```rust
fn values_mut(self: & mut Self) -> ValuesMut<K, V>
```



## indexmap::map::IndexMap::with_capacity

*Function*

Create a new map with capacity for `n` key-value pairs. (Does not
allocate if `n` is zero.)

Computes in **O(n)** time.

```rust
fn with_capacity(n: usize) -> Self
```



## indexmap::map::IndexMap::with_capacity_and_hasher

*Function*

Create a new map with capacity for `n` key-value pairs. (Does not
allocate if `n` is zero.)

Computes in **O(n)** time.

```rust
fn with_capacity_and_hasher(n: usize, hash_builder: S) -> Self
```



## indexmap::map::IndexMap::with_hasher

*Function*

Create a new map with `hash_builder`.

This function is `const`, so it
can be called in `static` contexts.

```rust
fn with_hasher(hash_builder: S) -> Self
```



