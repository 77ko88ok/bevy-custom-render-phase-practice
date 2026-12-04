**indexmap > set > IndexSet**

# Module: set::IndexSet

## Contents

**Functions**

- [`binary_search`](#binary_search) - Search over a sorted set for a value.
- [`binary_search_by`](#binary_search_by) - Search over a sorted set with a comparator function.
- [`binary_search_by_key`](#binary_search_by_key) - Search over a sorted set with an extraction function.
- [`difference`](#difference) - Return an iterator over the values that are in `self` but not `other`.
- [`drain`](#drain) - Clears the `IndexSet` in the given index range, returning those values
- [`extract_if`](#extract_if) - Creates an iterator which uses a closure to determine if a value should be removed,
- [`get_index_of`](#get_index_of) - Return item index, if it exists in the set
- [`insert`](#insert) - Insert the value into the set.
- [`insert_before`](#insert_before) - Insert the value into the set before the value at the given index, or at the end.
- [`intersection`](#intersection) - Return an iterator over the values that are in both `self` and `other`.
- [`iter`](#iter) - Return an iterator over the values of the set, in their order
- [`remove`](#remove) - Remove the value from the set, and return `true` if it was present.
- [`retain`](#retain) - Scan through each value in the set and keep those where the
- [`shift_insert`](#shift_insert) - Insert the value into the set at the given index.
- [`shift_remove`](#shift_remove) - Remove the value from the set, and return `true` if it was present.
- [`shift_take`](#shift_take) - Removes and returns the value in the set, if any, that is equal to the
- [`sort`](#sort) - Sort the set's values by their default ordering.
- [`sort_by`](#sort_by) - Sort the set's values in place using the comparison function `cmp`.
- [`sort_unstable`](#sort_unstable) - Sort the set's values by their default ordering.
- [`sort_unstable_by`](#sort_unstable_by) - Sort the set's values in place using the comparison function `cmp`.
- [`splice`](#splice) - Creates a splicing iterator that replaces the specified range in the set
- [`swap_remove`](#swap_remove) - Remove the value from the set, and return `true` if it was present.
- [`swap_take`](#swap_take) - Removes and returns the value in the set, if any, that is equal to the
- [`symmetric_difference`](#symmetric_difference) - Return an iterator over the values that are in `self` or `other`,
- [`union`](#union) - Return an iterator over all values that are in `self` or `other`.

---

## indexmap::set::IndexSet::binary_search

*Function*

Search over a sorted set for a value.

Returns the position where that value is present, or the position where it can be inserted
to maintain the sort. See [`slice::binary_search`] for more details.

Computes in **O(log(n))** time, which is notably less scalable than looking the value up
using [`get_index_of`][IndexSet::get_index_of], but this can also position missing values.

```rust
fn binary_search(self: &Self, x: &T) -> Result<usize, usize>
```



## indexmap::set::IndexSet::binary_search_by

*Function*

Search over a sorted set with a comparator function.

Returns the position where that value is present, or the position where it can be inserted
to maintain the sort. See [`slice::binary_search_by`] for more details.

Computes in **O(log(n))** time.

```rust
fn binary_search_by<'a, F>(self: &'a Self, f: F) -> Result<usize, usize>
```



## indexmap::set::IndexSet::binary_search_by_key

*Function*

Search over a sorted set with an extraction function.

Returns the position where that value is present, or the position where it can be inserted
to maintain the sort. See [`slice::binary_search_by_key`] for more details.

Computes in **O(log(n))** time.

```rust
fn binary_search_by_key<'a, B, F>(self: &'a Self, b: &B, f: F) -> Result<usize, usize>
```



## indexmap::set::IndexSet::difference

*Function*

Return an iterator over the values that are in `self` but not `other`.

Values are produced in the same order that they appear in `self`.

```rust
fn difference<'a, S2>(self: &'a Self, other: &'a IndexSet<T, S2>) -> Difference<'a, T, S2>
```



## indexmap::set::IndexSet::drain

*Function*

Clears the `IndexSet` in the given index range, returning those values
as a drain iterator.

The range may be any type that implements [`RangeBounds<usize>`],
including all of the `std::ops::Range*` types, or even a tuple pair of
`Bound` start and end values. To drain the set entirely, use `RangeFull`
like `set.drain(..)`.

This shifts down all entries following the drained range to fill the
gap, and keeps the allocated memory for reuse.

***Panics*** if the starting point is greater than the end point or if
the end point is greater than the length of the set.

```rust
fn drain<R>(self: & mut Self, range: R) -> Drain<T>
```



## indexmap::set::IndexSet::extract_if

*Function*

Creates an iterator which uses a closure to determine if a value should be removed,
for all values in the given range.

If the closure returns true, then the value is removed and yielded.
If the closure returns false, the value will remain in the list and will not be yielded
by the iterator.

The range may be any type that implements [`RangeBounds<usize>`],
including all of the `std::ops::Range*` types, or even a tuple pair of
`Bound` start and end values. To check the entire set, use `RangeFull`
like `set.extract_if(.., predicate)`.

If the returned `ExtractIf` is not exhausted, e.g. because it is dropped without iterating
or the iteration short-circuits, then the remaining elements will be retained.
Use [`retain`] with a negated predicate if you do not need the returned iterator.

[`retain`]: IndexSet::retain

***Panics*** if the starting point is greater than the end point or if
the end point is greater than the length of the set.

# Examples

Splitting a set into even and odd values, reusing the original set:

```
use indexmap::IndexSet;

let mut set: IndexSet<i32> = (0..8).collect();
let extracted: IndexSet<i32> = set.extract_if(.., |v| v % 2 == 0).collect();

let evens = extracted.into_iter().collect::<Vec<_>>();
let odds = set.into_iter().collect::<Vec<_>>();

assert_eq!(evens, vec![0, 2, 4, 6]);
assert_eq!(odds, vec![1, 3, 5, 7]);
```

```rust
fn extract_if<F, R>(self: & mut Self, range: R, pred: F) -> ExtractIf<T, F>
```



## indexmap::set::IndexSet::get_index_of

*Function*

Return item index, if it exists in the set

Computes in **O(1)** time (average).

```rust
fn get_index_of<Q>(self: &Self, value: &Q) -> Option<usize>
```



## indexmap::set::IndexSet::insert

*Function*

Insert the value into the set.

If an equivalent item already exists in the set, it returns
`false` leaving the original value in the set and without
altering its insertion order. Otherwise, it inserts the new
item and returns `true`.

Computes in **O(1)** time (amortized average).

```rust
fn insert(self: & mut Self, value: T) -> bool
```



## indexmap::set::IndexSet::insert_before

*Function*

Insert the value into the set before the value at the given index, or at the end.

If an equivalent item already exists in the set, it returns `false` leaving the
original value in the set, but moved to the new position. The returned index
will either be the given index or one less, depending on how the value moved.
(See [`shift_insert`](Self::shift_insert) for different behavior here.)

Otherwise, it inserts the new value exactly at the given index and returns `true`.

***Panics*** if `index` is out of bounds.
Valid indices are `0..=set.len()` (inclusive).

Computes in **O(n)** time (average).

# Examples

```
use indexmap::IndexSet;
let mut set: IndexSet<char> = ('a'..='z').collect();

// The new value '*' goes exactly at the given index.
assert_eq!(set.get_index_of(&'*'), None);
assert_eq!(set.insert_before(10, '*'), (10, true));
assert_eq!(set.get_index_of(&'*'), Some(10));

// Moving the value 'a' up will shift others down, so this moves *before* 10 to index 9.
assert_eq!(set.insert_before(10, 'a'), (9, false));
assert_eq!(set.get_index_of(&'a'), Some(9));
assert_eq!(set.get_index_of(&'*'), Some(10));

// Moving the value 'z' down will shift others up, so this moves to exactly 10.
assert_eq!(set.insert_before(10, 'z'), (10, false));
assert_eq!(set.get_index_of(&'z'), Some(10));
assert_eq!(set.get_index_of(&'*'), Some(11));

// Moving or inserting before the endpoint is also valid.
assert_eq!(set.len(), 27);
assert_eq!(set.insert_before(set.len(), '*'), (26, false));
assert_eq!(set.get_index_of(&'*'), Some(26));
assert_eq!(set.insert_before(set.len(), '+'), (27, true));
assert_eq!(set.get_index_of(&'+'), Some(27));
assert_eq!(set.len(), 28);
```

```rust
fn insert_before(self: & mut Self, index: usize, value: T) -> (usize, bool)
```



## indexmap::set::IndexSet::intersection

*Function*

Return an iterator over the values that are in both `self` and `other`.

Values are produced in the same order that they appear in `self`.

```rust
fn intersection<'a, S2>(self: &'a Self, other: &'a IndexSet<T, S2>) -> Intersection<'a, T, S2>
```



## indexmap::set::IndexSet::iter

*Function*

Return an iterator over the values of the set, in their order

```rust
fn iter(self: &Self) -> Iter<T>
```



## indexmap::set::IndexSet::remove

*Function*

Remove the value from the set, and return `true` if it was present.

**NOTE:** This is equivalent to [`.swap_remove(value)`][Self::swap_remove], replacing this
value's position with the last element, and it is deprecated in favor of calling that
explicitly. If you need to preserve the relative order of the values in the set, use
[`.shift_remove(value)`][Self::shift_remove] instead.

```rust
fn remove<Q>(self: & mut Self, value: &Q) -> bool
```



## indexmap::set::IndexSet::retain

*Function*

Scan through each value in the set and keep those where the
closure `keep` returns `true`.

The elements are visited in order, and remaining elements keep their
order.

Computes in **O(n)** time (average).

```rust
fn retain<F>(self: & mut Self, keep: F)
```



## indexmap::set::IndexSet::shift_insert

*Function*

Insert the value into the set at the given index.

If an equivalent item already exists in the set, it returns `false` leaving
the original value in the set, but moved to the given index.
Note that existing values **cannot** be moved to `index == set.len()`!
(See [`insert_before`](Self::insert_before) for different behavior here.)

Otherwise, it inserts the new value at the given index and returns `true`.

***Panics*** if `index` is out of bounds.
Valid indices are `0..set.len()` (exclusive) when moving an existing value, or
`0..=set.len()` (inclusive) when inserting a new value.

Computes in **O(n)** time (average).

# Examples

```
use indexmap::IndexSet;
let mut set: IndexSet<char> = ('a'..='z').collect();

// The new value '*' goes exactly at the given index.
assert_eq!(set.get_index_of(&'*'), None);
assert_eq!(set.shift_insert(10, '*'), true);
assert_eq!(set.get_index_of(&'*'), Some(10));

// Moving the value 'a' up to 10 will shift others down, including the '*' that was at 10.
assert_eq!(set.shift_insert(10, 'a'), false);
assert_eq!(set.get_index_of(&'a'), Some(10));
assert_eq!(set.get_index_of(&'*'), Some(9));

// Moving the value 'z' down to 9 will shift others up, including the '*' that was at 9.
assert_eq!(set.shift_insert(9, 'z'), false);
assert_eq!(set.get_index_of(&'z'), Some(9));
assert_eq!(set.get_index_of(&'*'), Some(10));

// Existing values can move to len-1 at most, but new values can insert at the endpoint.
assert_eq!(set.len(), 27);
assert_eq!(set.shift_insert(set.len() - 1, '*'), false);
assert_eq!(set.get_index_of(&'*'), Some(26));
assert_eq!(set.shift_insert(set.len(), '+'), true);
assert_eq!(set.get_index_of(&'+'), Some(27));
assert_eq!(set.len(), 28);
```

```should_panic
use indexmap::IndexSet;
let mut set: IndexSet<char> = ('a'..='z').collect();

// This is an invalid index for moving an existing value!
set.shift_insert(set.len(), 'a');
```

```rust
fn shift_insert(self: & mut Self, index: usize, value: T) -> bool
```



## indexmap::set::IndexSet::shift_remove

*Function*

Remove the value from the set, and return `true` if it was present.

Like [`Vec::remove`], the value is removed by shifting all of the
elements that follow it, preserving their relative order.
**This perturbs the index of all of those elements!**

Return `false` if `value` was not in the set.

Computes in **O(n)** time (average).

```rust
fn shift_remove<Q>(self: & mut Self, value: &Q) -> bool
```



## indexmap::set::IndexSet::shift_take

*Function*

Removes and returns the value in the set, if any, that is equal to the
given one.

Like [`Vec::remove`], the value is removed by shifting all of the
elements that follow it, preserving their relative order.
**This perturbs the index of all of those elements!**

Return `None` if `value` was not in the set.

Computes in **O(n)** time (average).

```rust
fn shift_take<Q>(self: & mut Self, value: &Q) -> Option<T>
```



## indexmap::set::IndexSet::sort

*Function*

Sort the set's values by their default ordering.

This is a stable sort -- but equivalent values should not normally coexist in
a set at all, so [`sort_unstable`][Self::sort_unstable] is preferred
because it is generally faster and doesn't allocate auxiliary memory.

See [`sort_by`](Self::sort_by) for details.

```rust
fn sort(self: & mut Self)
```



## indexmap::set::IndexSet::sort_by

*Function*

Sort the set's values in place using the comparison function `cmp`.

Computes in **O(n log n)** time and **O(n)** space. The sort is stable.

```rust
fn sort_by<F>(self: & mut Self, cmp: F)
```



## indexmap::set::IndexSet::sort_unstable

*Function*

Sort the set's values by their default ordering.

See [`sort_unstable_by`](Self::sort_unstable_by) for details.

```rust
fn sort_unstable(self: & mut Self)
```



## indexmap::set::IndexSet::sort_unstable_by

*Function*

Sort the set's values in place using the comparison function `cmp`.

Computes in **O(n log n)** time. The sort is unstable.

```rust
fn sort_unstable_by<F>(self: & mut Self, cmp: F)
```



## indexmap::set::IndexSet::splice

*Function*

Creates a splicing iterator that replaces the specified range in the set
with the given `replace_with` iterator and yields the removed items.
`replace_with` does not need to be the same length as `range`.

The `range` is removed even if the iterator is not consumed until the
end. It is unspecified how many elements are removed from the set if the
`Splice` value is leaked.

The input iterator `replace_with` is only consumed when the `Splice`
value is dropped. If a value from the iterator matches an existing entry
in the set (outside of `range`), then the original will be unchanged.
Otherwise, the new value will be inserted in the replaced `range`.

***Panics*** if the starting point is greater than the end point or if
the end point is greater than the length of the set.

# Examples

```
use indexmap::IndexSet;

let mut set = IndexSet::from([0, 1, 2, 3, 4]);
let new = [5, 4, 3, 2, 1];
let removed: Vec<_> = set.splice(2..4, new).collect();

// 1 and 4 kept their positions, while 5, 3, and 2 were newly inserted.
assert!(set.into_iter().eq([0, 1, 5, 3, 2, 4]));
assert_eq!(removed, &[2, 3]);
```

```rust
fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<<I as >::IntoIter, T, S>
```



## indexmap::set::IndexSet::swap_remove

*Function*

Remove the value from the set, and return `true` if it was present.

Like [`Vec::swap_remove`], the value is removed by swapping it with the
last element of the set and popping it off. **This perturbs
the position of what used to be the last element!**

Return `false` if `value` was not in the set.

Computes in **O(1)** time (average).

```rust
fn swap_remove<Q>(self: & mut Self, value: &Q) -> bool
```



## indexmap::set::IndexSet::swap_take

*Function*

Removes and returns the value in the set, if any, that is equal to the
given one.

Like [`Vec::swap_remove`], the value is removed by swapping it with the
last element of the set and popping it off. **This perturbs
the position of what used to be the last element!**

Return `None` if `value` was not in the set.

Computes in **O(1)** time (average).

```rust
fn swap_take<Q>(self: & mut Self, value: &Q) -> Option<T>
```



## indexmap::set::IndexSet::symmetric_difference

*Function*

Return an iterator over the values that are in `self` or `other`,
but not in both.

Values from `self` are produced in their original order, followed by
values from `other` in their original order.

```rust
fn symmetric_difference<'a, S2>(self: &'a Self, other: &'a IndexSet<T, S2>) -> SymmetricDifference<'a, T, S, S2>
```



## indexmap::set::IndexSet::union

*Function*

Return an iterator over all values that are in `self` or `other`.

Values from `self` are produced in their original order, followed by
values that are unique to `other` in their original order.

```rust
fn union<'a, S2>(self: &'a Self, other: &'a IndexSet<T, S2>) -> Union<'a, T, S>
```



