**read_fonts > collections > range_set**

# Module: collections::range_set

## Contents

**Structs**

- [`RangeSet`](#rangeset) - A set of disjoint ranges over numeric types.

**Traits**

- [`OrdAdjacency`](#ordadjacency) - Allows a two values to be tested for adjacency.

---

## read_fonts::collections::range_set::OrdAdjacency

*Trait*

Allows a two values to be tested for adjacency.

**Methods:**

- `are_adjacent`: Returns true if self is adjacent on either side of rhs.



## read_fonts::collections::range_set::RangeSet

*Struct*

A set of disjoint ranges over numeric types.

Overlapping and adjacent ranges are automatically merged together.

**Generic Parameters:**
- T

**Methods:**

- `fn is_empty(self: &Self) -> bool`
- `fn insert(self: & mut Self, range: RangeInclusive<T>)` - Insert a range into this set, automatically merging with existing ranges as needed.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the contained ranges.
- `fn intersection<'a>(self: &'a Self, other: &'a Self) -> impl Trait` - Returns an iterator over the intersection of this and other.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), std::fmt::Error>`
- **Default**
  - `fn default() -> Self`



