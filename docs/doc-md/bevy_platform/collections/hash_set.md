**bevy_platform > collections > hash_set**

# Module: collections::hash_set

## Contents

**Structs**

- [`HashSet`](#hashset) - New-type for [`HashSet`](hb::HashSet) with [`FixedHasher`] as the default hashing provider.

**Type Aliases**

- [`Entry`](#entry) - Shortcut for [`Entry`](hb::Entry) with [`FixedHasher`] as the default hashing provider.

---

## bevy_platform::collections::hash_set::Entry

*Type Alias*: `hb::Entry<'a, T, S>`

Shortcut for [`Entry`](hb::Entry) with [`FixedHasher`] as the default hashing provider.



## bevy_platform::collections::hash_set::HashSet

*Struct*

New-type for [`HashSet`](hb::HashSet) with [`FixedHasher`] as the default hashing provider.
Can be trivially converted to and from a [hashbrown] [`HashSet`](hb::HashSet) using [`From`].

A new-type is used instead of a type alias due to critical methods like [`new`](hb::HashSet::new)
being incompatible with Bevy's choice of default hasher.

Unlike [`hashbrown::HashSet`], [`HashSet`] defaults to [`FixedHasher`]
instead of [`RandomState`](crate::hash::RandomState).
This provides determinism by default with an acceptable compromise to denial
of service resistance in the context of a game engine.

**Generic Parameters:**
- T
- S

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates an empty [`HashSet`].
- `fn with_capacity(capacity: usize) -> Self` - Creates an empty [`HashSet`] with the specified capacity.
- `fn capacity(self: &Self) -> usize` - Returns the number of elements the set can hold without reallocating.
- `fn iter(self: &Self) -> Iter<T>` - An iterator visiting all elements in arbitrary order.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the set.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the set contains no elements.
- `fn drain(self: & mut Self) -> Drain<T>` - Clears the set, returning all elements in an iterator.
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate.
- `fn extract_if<F>(self: & mut Self, f: F) -> ExtractIf<T, F>` - Drains elements which are true under the given predicate,
- `fn clear(self: & mut Self)` - Clears the set, removing all values.
- `fn with_hasher(hasher: S) -> Self` - Creates a new empty hash set which will use the given hasher to hash
- `fn with_capacity_and_hasher(capacity: usize, hasher: S) -> Self` - Creates an empty [`HashSet`] with the specified capacity, using
- `fn hasher(self: &Self) -> &S` - Returns a reference to the set's [`BuildHasher`].
- `fn into_inner(self: Self) -> hb::HashSet<T, S>` - Takes the inner [`HashSet`](hb::HashSet) out of this wrapper.
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more elements to be inserted
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), hashbrown::TryReserveError>` - Tries to reserve capacity for at least `additional` more elements to be inserted
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the set as much as possible. It will drop
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity of the set with a lower limit. It will drop
- `fn difference<'a>(self: &'a Self, other: &'a Self) -> Difference<'a, T, S>` - Visits the values representing the difference,
- `fn symmetric_difference<'a>(self: &'a Self, other: &'a Self) -> SymmetricDifference<'a, T, S>` - Visits the values representing the symmetric difference,
- `fn intersection<'a>(self: &'a Self, other: &'a Self) -> Intersection<'a, T, S>` - Visits the values representing the intersection,
- `fn union<'a>(self: &'a Self, other: &'a Self) -> Union<'a, T, S>` - Visits the values representing the union,
- `fn contains<Q>(self: &Self, value: &Q) -> bool` - Returns `true` if the set contains a value.
- `fn get<Q>(self: &Self, value: &Q) -> Option<&T>` - Returns a reference to the value in the set, if any, that is equal to the given value.
- `fn get_or_insert(self: & mut Self, value: T) -> &T` - Inserts the given `value` into the set if it is not present, then
- `fn get_or_insert_with<Q, F>(self: & mut Self, value: &Q, f: F) -> &T` - Inserts a value computed from `f` into the set if the given `value` is
- `fn entry(self: & mut Self, value: T) -> Entry<T, S>` - Gets the given value's corresponding entry in the set for in-place manipulation.
- `fn is_disjoint(self: &Self, other: &Self) -> bool` - Returns `true` if `self` has no elements in common with `other`.
- `fn is_subset(self: &Self, other: &Self) -> bool` - Returns `true` if the set is a subset of another,
- `fn is_superset(self: &Self, other: &Self) -> bool` - Returns `true` if the set is a superset of another,
- `fn insert(self: & mut Self, value: T) -> bool` - Adds a value to the set.
- `fn replace(self: & mut Self, value: T) -> Option<T>` - Adds a value to the set, replacing the existing value, if any, that is equal to the given
- `fn remove<Q>(self: & mut Self, value: &Q) -> bool` - Removes a value from the set. Returns whether the value was
- `fn take<Q>(self: & mut Self, value: &Q) -> Option<T>` - Removes and returns the value in the set, if any, that is equal to the given one.
- `fn allocation_size(self: &Self) -> usize` - Returns the total amount of memory allocated internally by the hash
- `fn insert_unique_unchecked(self: & mut Self, value: T) -> &T` - Insert a value the set without checking if the value already exists in the set.

**Traits:** Eq

**Trait Implementations:**

- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &HashSet<T, S>)` - Modifies this set to contain the symmetric difference of `self` and `rhs`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &HashSet<T, S>)` - Modifies this set to contain the union of `self` and `rhs`.
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(value: hb::HashSet<T, S>) -> Self`
- **From**
  - `fn from(value: crate::collections::HashMap<T, (), S>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **From**
  - `fn from(value: [T; N]) -> Self`
- **Extend**
  - `fn extend<U>(self: & mut Self, iter: U)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &HashSet<T, S>)` - Modifies this set to contain the difference of `self` and `rhs`.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Serialize**
  - `fn serialize<U>(self: &Self, serializer: U) -> Result<<U as >::Ok, <U as >::Error>`
- **FromIterator**
  - `fn from_iter<U>(iter: U) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &HashSet<T, S>)` - Modifies this set to contain the intersection of `self` and `rhs`.
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



