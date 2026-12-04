**read_fonts > collections > int_set**

# Module: collections::int_set

## Contents

**Modules**

- [`sparse_bit_set`](#sparse_bit_set) - Provides serialization of [`IntSet`]'s to a highly compact bitset format as defined in the

**Structs**

- [`InDomain`](#indomain) - Marks a mapped value as being in the domain of `T` for [`Domain`].
- [`IntSet`](#intset) - A fast & efficient invertible ordered set for small (up to 32-bit) unsigned integer types.

**Traits**

- [`Domain`](#domain) - Defines the domain of `IntSet` member types.

---

## read_fonts::collections::int_set::Domain

*Trait*

Defines the domain of `IntSet` member types.

Members of `IntSet` must implement this trait. Members of `IntSet`'s must meet the following
conditions to be used in an `IntSet`:

1. Every possible unique value of `T` must be able map to and from a unique `u32`
   integer.

2. The mapped `u32` values must retain the same ordering as the values in `T`.

3. `ordered_values`() must iterate over all values in `T` in sorted order (ascending).

`from_u32`() will only ever be called with u32 values that are part of the domain of T as defined
by an implementation of this trait. So it doesn't need to correctly handle values
that are outside the domain of `T`.

**Methods:**

- `to_u32`: Converts this value of `T` to a value in u32.
- `contains`: Returns `true` if the value is part of this domain.
- `from_u32`: Converts a mapped u32 value back to T.
- `is_continuous`: Returns true if all u32 values between the mapped u32 min and mapped u32 max value of T are used.
- `ordered_values`: Returns an iterator which iterates over all values in the domain of `T`
- `ordered_values_range`: Return an iterator which iterates over all values of T in the given range.
- `count`: Returns the number of members in the domain.



## read_fonts::collections::int_set::InDomain

*Struct*

Marks a mapped value as being in the domain of `T` for [`Domain`].

See [`Domain`] for more information.

**Tuple Struct**: `()`

**Methods:**

- `fn value(self: &Self) -> u32`



## read_fonts::collections::int_set::IntSet

*Struct*

A fast & efficient invertible ordered set for small (up to 32-bit) unsigned integer types.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over all members of the set in sorted ascending order.
- `fn inclusive_iter(self: &Self) -> Option<impl Trait>` - If this is an inclusive membership set then returns an iterator over the members, otherwise returns `None`.
- `fn iter_after(self: &Self, value: T) -> impl Trait` - Returns an iterator over the members of this set that are after `value` in ascending order.
- `fn range<R>(self: &Self, range: R) -> impl Trait` - Returns an iterator over members of this set that are in `range`.
- `fn iter_ranges(self: &Self) -> impl Trait` - Returns an iterator over all disjoint ranges of values within the set in sorted ascending order.
- `fn iter_excluded_ranges(self: &Self) -> impl Trait` - Returns an iterator over all disjoint ranges of values not within the set in sorted ascending order.
- `fn insert(self: & mut Self, val: T) -> bool` - Adds a value to the set.
- `fn insert_range(self: & mut Self, range: RangeInclusive<T>)` - Add all values in range as members of this set.
- `fn extend_unsorted<U>(self: & mut Self, iter: U)` - An alternate version of [`extend()`] which is optimized for inserting an unsorted iterator of values.
- `fn remove(self: & mut Self, val: T) -> bool` - Removes a value from the set. Returns whether the value was present in the set.
- `fn remove_all<U>(self: & mut Self, iter: U)`
- `fn remove_range(self: & mut Self, range: RangeInclusive<T>)` - Removes all values in range as members of this set.
- `fn union(self: & mut Self, other: &IntSet<T>)` - Sets the members of this set to the union of self and other.
- `fn intersect(self: & mut Self, other: &IntSet<T>)` - Sets the members of this set to the intersection of self and other.
- `fn subtract(self: & mut Self, other: &IntSet<T>)` - Sets the members of this set to self - other.
- `fn intersects_range(self: &Self, range: RangeInclusive<T>) -> bool` - Returns true if this set contains at least one element in 'range'.
- `fn intersects_set(self: &Self, other: &IntSet<T>) -> bool` - Returns true if this set contains at least one element in 'other'.
- `fn first(self: &Self) -> Option<T>` - Returns first element in the set, if any. This element is always the minimum of all elements in the set.
- `fn last(self: &Self) -> Option<T>` - Returns the last element in the set, if any. This element is always the maximum of all elements in the set.
- `fn contains(self: &Self, val: T) -> bool` - Returns `true` if the set contains a value.
- `fn len(self: &Self) -> u64` - Returns the number of members in this set.
- `fn is_empty(self: &Self) -> bool` - Return true if there are no members in this set.
- `fn from_sparse_bit_set(data: &[u8]) -> Result<IntSet<u32>, DecodingError>` - Populate this set with the values obtained from decoding the provided sparse bit set bytes.
- `fn from_sparse_bit_set_bounded(data: &[u8], bias: u32, max_value: u32) -> Result<(IntSet<u32>, &[u8]), DecodingError>` - Populate this set with the values obtained from decoding the provided sparse bit set bytes.
- `fn to_sparse_bit_set(self: &Self) -> Vec<u8>` - Encode this set as a sparse bit set byte encoding.
- `fn new() -> Self` - Create a new, (empty) `IntSet`.
- `fn empty() -> Self` - Create a new empty set (inclusive).
- `fn all() -> Self` - Create a new set which contains all integers (exclusive).
- `fn is_inverted(self: &Self) -> bool` - Returns true if this set is inverted (has exclusive membership).
- `fn invert(self: & mut Self)` - Return the inverted version of this set.
- `fn clear(self: & mut Self)` - Clears the set, removing all values.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> IntSet<T>`
- **Extend**
  - `fn extend<U>(self: & mut Self, iter: U)` - Extends a collection with the contents of an iterator.
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **From**
  - `fn from(value: [T; N]) -> Self`



## Module: sparse_bit_set

Provides serialization of [`IntSet`]'s to a highly compact bitset format as defined in the
IFT specification:

<https://w3c.github.io/IFT/Overview.html#sparse-bit-set-decoding>



