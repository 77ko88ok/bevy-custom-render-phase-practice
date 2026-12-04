**hashbrown > set**

# Module: set

## Contents

**Structs**

- [`Difference`](#difference) - A lazy iterator producing elements in the difference of `HashSet`s.
- [`Drain`](#drain) - A draining iterator over the items of a `HashSet`.
- [`ExtractIf`](#extractif) - A draining iterator over entries of a `HashSet` which don't satisfy the predicate `f`.
- [`HashSet`](#hashset) - A hash set implemented as a `HashMap` where the value is `()`.
- [`Intersection`](#intersection) - A lazy iterator producing elements in the intersection of `HashSet`s.
- [`IntoIter`](#intoiter) - An owning iterator over the items of a `HashSet`.
- [`Iter`](#iter) - An iterator over the items of a `HashSet`.
- [`OccupiedEntry`](#occupiedentry) - A view into an occupied entry in a `HashSet`.
- [`SymmetricDifference`](#symmetricdifference) - A lazy iterator producing elements in the symmetric difference of `HashSet`s.
- [`Union`](#union) - A lazy iterator producing elements in the union of `HashSet`s.
- [`VacantEntry`](#vacantentry) - A view into a vacant entry in a `HashSet`.

**Enums**

- [`Entry`](#entry) - A view into a single entry in a set, which may either be vacant or occupied.

---

## hashbrown::set::Difference

*Struct*

A lazy iterator producing elements in the difference of `HashSet`s.

This `struct` is created by the [`difference`] method on [`HashSet`].
See its documentation for more.

[`HashSet`]: struct.HashSet.html
[`difference`]: struct.HashSet.html#method.difference

**Generic Parameters:**
- 'a
- T
- S
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## hashbrown::set::Drain

*Struct*

A draining iterator over the items of a `HashSet`.

This `struct` is created by the [`drain`] method on [`HashSet`].
See its documentation for more.

[`HashSet`]: struct.HashSet.html
[`drain`]: struct.HashSet.html#method.drain

**Generic Parameters:**
- 'a
- K
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<K>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::set::Entry

*Enum*

A view into a single entry in a set, which may either be vacant or occupied.

This `enum` is constructed from the [`entry`] method on [`HashSet`].

[`HashSet`]: struct.HashSet.html
[`entry`]: struct.HashSet.html#method.entry

# Examples

```
use hashbrown::hash_set::{Entry, HashSet, OccupiedEntry};

let mut set = HashSet::new();
set.extend(["a", "b", "c"]);
assert_eq!(set.len(), 3);

// Existing value (insert)
let entry: Entry<_, _> = set.entry("a");
let _raw_o: OccupiedEntry<_, _> = entry.insert();
assert_eq!(set.len(), 3);
// Nonexistent value (insert)
set.entry("d").insert();

// Existing value (or_insert)
set.entry("b").or_insert();
// Nonexistent value (or_insert)
set.entry("e").or_insert();

println!("Our HashSet: {:?}", set);

let mut vec: Vec<_> = set.iter().copied().collect();
// The `Iter` iterator produces items in arbitrary order, so the
// items must be sorted to test them against a sorted array.
vec.sort_unstable();
assert_eq!(vec, ["a", "b", "c", "d", "e"]);
```

**Generic Parameters:**
- 'a
- T
- S
- A

**Variants:**
- `Occupied(OccupiedEntry<'a, T, S, A>)` - An occupied entry.
- `Vacant(VacantEntry<'a, T, S, A>)` - A vacant entry.

**Methods:**

- `fn insert(self: Self) -> OccupiedEntry<'a, T, S, A>` - Sets the value of the entry, and returns an `OccupiedEntry`.
- `fn or_insert(self: Self)` - Ensures a value is in the entry by inserting if it was vacant.
- `fn get(self: &Self) -> &T` - Returns a reference to this entry's value.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::set::ExtractIf

*Struct*

A draining iterator over entries of a `HashSet` which don't satisfy the predicate `f`.

This `struct` is created by the [`extract_if`] method on [`HashSet`]. See its
documentation for more.

[`extract_if`]: struct.HashSet.html#method.extract_if
[`HashSet`]: struct.HashSet.html

**Generic Parameters:**
- 'a
- K
- F
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## hashbrown::set::HashSet

*Struct*

A hash set implemented as a `HashMap` where the value is `()`.

As with the [`HashMap`] type, a `HashSet` requires that the elements
implement the [`Eq`] and [`Hash`] traits. This can frequently be achieved by
using `#[derive(PartialEq, Eq, Hash)]`. If you implement these yourself,
it is important that the following property holds:

```text
k1 == k2 -> hash(k1) == hash(k2)
```

In other words, if two keys are equal, their hashes must be equal.


It is a logic error for an item to be modified in such a way that the
item's hash, as determined by the [`Hash`] trait, or its equality, as
determined by the [`Eq`] trait, changes while it is in the set. This is
normally only possible through [`Cell`], [`RefCell`], global state, I/O, or
unsafe code.

It is also a logic error for the [`Hash`] implementation of a key to panic.
This is generally only possible if the trait is implemented manually. If a
panic does occur then the contents of the `HashSet` may become corrupted and
some items may be dropped from the table.

# Examples

```
use hashbrown::HashSet;
// Type inference lets us omit an explicit type signature (which
// would be `HashSet<String>` in this example).
let mut books = HashSet::new();

// Add some books.
books.insert("A Dance With Dragons".to_string());
books.insert("To Kill a Mockingbird".to_string());
books.insert("The Odyssey".to_string());
books.insert("The Great Gatsby".to_string());

// Check for a specific one.
if !books.contains("The Winds of Winter") {
    println!("We have {} books, but The Winds of Winter ain't one.",
             books.len());
}

// Remove a book.
books.remove("The Odyssey");

// Iterate over everything.
for book in &books {
    println!("{}", book);
}
```

The easiest way to use `HashSet` with a custom type is to derive
[`Eq`] and [`Hash`]. We must also derive [`PartialEq`]. This will in the
future be implied by [`Eq`].

```
use hashbrown::HashSet;
#[derive(Hash, Eq, PartialEq, Debug)]
struct Viking {
    name: String,
    power: usize,
}

let mut vikings = HashSet::new();

vikings.insert(Viking { name: "Einar".to_string(), power: 9 });
vikings.insert(Viking { name: "Einar".to_string(), power: 9 });
vikings.insert(Viking { name: "Olaf".to_string(), power: 4 });
vikings.insert(Viking { name: "Harald".to_string(), power: 8 });

// Use derived implementation to print the vikings.
for x in &vikings {
    println!("{:?}", x);
}
```

A `HashSet` with fixed list of elements can be initialized from an array:

```
use hashbrown::HashSet;

let viking_names: HashSet<&'static str> =
    [ "Einar", "Olaf", "Harald" ].into_iter().collect();
// use the values stored in the set
```

[`Cell`]: https://doc.rust-lang.org/std/cell/struct.Cell.html
[`Eq`]: https://doc.rust-lang.org/std/cmp/trait.Eq.html
[`Hash`]: https://doc.rust-lang.org/std/hash/trait.Hash.html
[`HashMap`]: struct.HashMap.html
[`PartialEq`]: https://doc.rust-lang.org/std/cmp/trait.PartialEq.html
[`RefCell`]: https://doc.rust-lang.org/std/cell/struct.RefCell.html

**Generic Parameters:**
- T
- S
- A

**Methods:**

- `fn new() -> Self` - Creates an empty `HashSet`.
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty `HashSet` with the specified capacity.
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more elements to be inserted
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Tries to reserve capacity for at least `additional` more elements to be inserted
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the set as much as possible. It will drop
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity of the set with a lower limit. It will drop
- `fn difference<'a>(self: &'a Self, other: &'a Self) -> Difference<'a, T, S, A>` - Visits the values representing the difference,
- `fn symmetric_difference<'a>(self: &'a Self, other: &'a Self) -> SymmetricDifference<'a, T, S, A>` - Visits the values representing the symmetric difference,
- `fn intersection<'a>(self: &'a Self, other: &'a Self) -> Intersection<'a, T, S, A>` - Visits the values representing the intersection,
- `fn union<'a>(self: &'a Self, other: &'a Self) -> Union<'a, T, S, A>` - Visits the values representing the union,
- `fn contains<Q>(self: &Self, value: &Q) -> bool` - Returns `true` if the set contains a value.
- `fn get<Q>(self: &Self, value: &Q) -> Option<&T>` - Returns a reference to the value in the set, if any, that is equal to the given value.
- `fn get_or_insert(self: & mut Self, value: T) -> &T` - Inserts the given `value` into the set if it is not present, then
- `fn get_or_insert_with<Q, F>(self: & mut Self, value: &Q, f: F) -> &T` - Inserts a value computed from `f` into the set if the given `value` is
- `fn entry(self: & mut Self, value: T) -> Entry<T, S, A>` - Gets the given value's corresponding entry in the set for in-place manipulation.
- `fn is_disjoint(self: &Self, other: &Self) -> bool` - Returns `true` if `self` has no elements in common with `other`.
- `fn is_subset(self: &Self, other: &Self) -> bool` - Returns `true` if the set is a subset of another,
- `fn is_superset(self: &Self, other: &Self) -> bool` - Returns `true` if the set is a superset of another,
- `fn insert(self: & mut Self, value: T) -> bool` - Adds a value to the set.
- `fn insert_unique_unchecked(self: & mut Self, value: T) -> &T` - Insert a value the set without checking if the value already exists in the set.
- `fn replace(self: & mut Self, value: T) -> Option<T>` - Adds a value to the set, replacing the existing value, if any, that is equal to the given
- `fn remove<Q>(self: & mut Self, value: &Q) -> bool` - Removes a value from the set. Returns whether the value was
- `fn take<Q>(self: & mut Self, value: &Q) -> Option<T>` - Removes and returns the value in the set, if any, that is equal to the given one.
- `fn allocation_size(self: &Self) -> usize` - Returns the total amount of memory allocated internally by the hash
- `fn with_hasher(hasher: S) -> Self` - Creates a new empty hash set which will use the given hasher to hash
- `fn with_capacity_and_hasher(capacity: usize, hasher: S) -> Self` - Creates an empty `HashSet` with the specified capacity, using
- `fn allocator(self: &Self) -> &A` - Returns a reference to the underlying allocator.
- `fn with_hasher_in(hasher: S, alloc: A) -> Self` - Creates a new empty hash set which will use the given hasher to hash
- `fn with_capacity_and_hasher_in(capacity: usize, hasher: S, alloc: A) -> Self` - Creates an empty `HashSet` with the specified capacity, using
- `fn hasher(self: &Self) -> &S` - Returns a reference to the set's [`BuildHasher`].
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the set can hold without reallocating.
- `fn iter(self: &Self) -> Iter<T>` - An iterator visiting all elements in arbitrary order.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the set.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the set contains no elements.
- `fn drain(self: & mut Self) -> Drain<T, A>` - Clears the set, returning all elements in an iterator.
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate.
- `fn extract_if<F>(self: & mut Self, f: F) -> ExtractIf<T, F, A>` - Drains elements which are true under the given predicate,
- `fn clear(self: & mut Self)` - Clears the set, removing all values.
- `fn new_in(alloc: A) -> Self` - Creates an empty `HashSet`.
- `fn with_capacity_in(capacity: usize, alloc: A) -> Self` - Creates an empty `HashSet` with the specified capacity.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &HashSet<T, S, A>)` - Modifies this set to contain the symmetric difference of `self` and `rhs`.
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &HashSet<T, S, A>)` - Modifies this set to contain the difference of `self` and `rhs`.
- **Default**
  - `fn default() -> Self` - Creates an empty `HashSet<T, S>` with the `Default` value for the hasher.
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **From**
  - `fn from(map: HashMap<T, (), S, A>) -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &HashSet<T, S, A>)` - Modifies this set to contain the union of `self` and `rhs`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **IntoIterator**
  - `fn into_iter(self: Self) -> IntoIter<T, A>` - Creates a consuming iterator, that is, one that moves each value out
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &HashSet<T, S, A>)` - Modifies this set to contain the intersection of `self` and `rhs`.
- **From**
  - `fn from(arr: [T; N]) -> Self` - # Examples
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::set::Intersection

*Struct*

A lazy iterator producing elements in the intersection of `HashSet`s.

This `struct` is created by the [`intersection`] method on [`HashSet`].
See its documentation for more.

[`HashSet`]: struct.HashSet.html
[`intersection`]: struct.HashSet.html#method.intersection

**Generic Parameters:**
- 'a
- T
- S
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::set::IntoIter

*Struct*

An owning iterator over the items of a `HashSet`.

This `struct` is created by the [`into_iter`] method on [`HashSet`]
(provided by the `IntoIterator` trait). See its documentation for more.

[`HashSet`]: struct.HashSet.html
[`into_iter`]: struct.HashSet.html#method.into_iter

**Generic Parameters:**
- K
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<K>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



## hashbrown::set::Iter

*Struct*

An iterator over the items of a `HashSet`.

This `struct` is created by the [`iter`] method on [`HashSet`].
See its documentation for more.

[`HashSet`]: struct.HashSet.html
[`iter`]: struct.HashSet.html#method.iter

**Generic Parameters:**
- 'a
- K

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a K>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::set::OccupiedEntry

*Struct*

A view into an occupied entry in a `HashSet`.
It is part of the [`Entry`] enum.

[`Entry`]: enum.Entry.html

# Examples

```
use hashbrown::hash_set::{Entry, HashSet, OccupiedEntry};

let mut set = HashSet::new();
set.extend(["a", "b", "c"]);

let _entry_o: OccupiedEntry<_, _> = set.entry("a").insert();
assert_eq!(set.len(), 3);

// Existing key
match set.entry("a") {
    Entry::Vacant(_) => unreachable!(),
    Entry::Occupied(view) => {
        assert_eq!(view.get(), &"a");
    }
}

assert_eq!(set.len(), 3);

// Existing key (take)
match set.entry("c") {
    Entry::Vacant(_) => unreachable!(),
    Entry::Occupied(view) => {
        assert_eq!(view.remove(), "c");
    }
}
assert_eq!(set.get(&"c"), None);
assert_eq!(set.len(), 2);
```

**Generic Parameters:**
- 'a
- T
- S
- A

**Methods:**

- `fn get(self: &Self) -> &T` - Gets a reference to the value in the entry.
- `fn remove(self: Self) -> T` - Takes the value out of the entry, and returns it.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::set::SymmetricDifference

*Struct*

A lazy iterator producing elements in the symmetric difference of `HashSet`s.

This `struct` is created by the [`symmetric_difference`] method on
[`HashSet`]. See its documentation for more.

[`HashSet`]: struct.HashSet.html
[`symmetric_difference`]: struct.HashSet.html#method.symmetric_difference

**Generic Parameters:**
- 'a
- T
- S
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## hashbrown::set::Union

*Struct*

A lazy iterator producing elements in the union of `HashSet`s.

This `struct` is created by the [`union`] method on [`HashSet`].
See its documentation for more.

[`HashSet`]: struct.HashSet.html
[`union`]: struct.HashSet.html#method.union

**Generic Parameters:**
- 'a
- T
- S
- A

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## hashbrown::set::VacantEntry

*Struct*

A view into a vacant entry in a `HashSet`.
It is part of the [`Entry`] enum.

[`Entry`]: enum.Entry.html

# Examples

```
use hashbrown::hash_set::{Entry, HashSet, VacantEntry};

let mut set = HashSet::<&str>::new();

let entry_v: VacantEntry<_, _> = match set.entry("a") {
    Entry::Vacant(view) => view,
    Entry::Occupied(_) => unreachable!(),
};
entry_v.insert();
assert!(set.contains("a") && set.len() == 1);

// Nonexistent key (insert)
match set.entry("b") {
    Entry::Vacant(view) => { view.insert(); },
    Entry::Occupied(_) => unreachable!(),
}
assert!(set.contains("b") && set.len() == 2);
```

**Generic Parameters:**
- 'a
- T
- S
- A

**Methods:**

- `fn get(self: &Self) -> &T` - Gets a reference to the value that would be used when inserting
- `fn into_value(self: Self) -> T` - Take ownership of the value.
- `fn insert(self: Self) -> OccupiedEntry<'a, T, S, A>` - Sets the value of the entry with the `VacantEntry`'s value.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



