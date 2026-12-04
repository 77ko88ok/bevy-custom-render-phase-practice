**read_fonts > collections > int_set > bitset**

# Module: collections::int_set::bitset

## Contents

**Structs**

- [`U32Set`](#u32set) - A fast, efficient, sparse, & ordered `u32` set.

---

## read_fonts::collections::int_set::bitset::U32Set

*Struct*

A fast, efficient, sparse, & ordered `u32` set.

For a higher-level API that supports inversion and generic int types, use [`super::IntSet`]

**Methods:**

- `fn insert(self: & mut Self, val: u32) -> bool` - Add val as a member of this set.
- `fn insert_range(self: & mut Self, range: RangeInclusive<u32>)` - Add all values in range as members of this set.
- `fn extend_unsorted<U>(self: & mut Self, iter: U)` - An alternate version of [`extend()`] which is optimized for inserting an unsorted
- `fn remove(self: & mut Self, val: u32) -> bool` - Remove val from this set.
- `fn remove_all<U>(self: & mut Self, iter: U)`
- `fn remove_range(self: & mut Self, range: RangeInclusive<u32>)` - Removes all values in range as members of this set.
- `fn contains(self: &Self, val: u32) -> bool` - Returns true if val is a member of this set.
- `fn intersects_set(self: &Self, other: &U32Set) -> bool`
- `fn empty() -> U32Set`
- `fn clear(self: & mut Self)` - Remove all members from this set.
- `fn is_empty(self: &Self) -> bool` - Return true if there are no members in this set.
- `fn len(self: &Self) -> u64` - Returns the number of members in this set.
- `fn union(self: & mut Self, other: &U32Set)` - Sets the members of this set to the union of self and other.
- `fn intersect(self: & mut Self, other: &U32Set)` - Sets the members of this set to the intersection of self and other.
- `fn subtract(self: & mut Self, other: &U32Set)` - Sets the members of this set to self - other.
- `fn reversed_subtract(self: & mut Self, other: &U32Set)` - Sets the members of this set to other - self.
- `fn iter(self: &Self) -> impl Trait` - Iterator over the members of this set. In sorted order (ascending).
- `fn iter_from(self: &Self, value: u32) -> impl Trait` - Iterator over the members of this set starting from value.
- `fn iter_ranges(self: &Self) -> impl Trait` - Iterate over the ranges of contiguous values in this set.

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Extend**
  - `fn extend<U>(self: & mut Self, iter: U)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`



