**zerovec > map2d > cursor**

# Module: map2d::cursor

## Contents

**Structs**

- [`ZeroMap2dCursor`](#zeromap2dcursor) - An intermediate state of queries over [`ZeroMap2d`] and [`ZeroMap2dBorrowed`].

---

## zerovec::map2d::cursor::ZeroMap2dCursor

*Struct*

An intermediate state of queries over [`ZeroMap2d`] and [`ZeroMap2dBorrowed`].

**Generic Parameters:**
- 'l
- 'a
- K0
- K1
- V

**Methods:**

- `fn iter1_copied(self: &Self) -> impl Trait` - Borrow an ordered iterator over keys1 and values for a particular key0.
- `fn into_iter1_copied(self: Self) -> impl Trait` - Transform this cursor into an ordered iterator over keys1 for a particular key0.
- `fn get1(self: &Self, key1: &K1) -> Option<&'l <V as >::GetType>` - Gets the value for a key1 from this cursor, or `None` if key1 is not in the map.
- `fn get1_by<impl FnMut(&K1) -> Ordering>(self: &Self, predicate: impl Trait) -> Option<&'l <V as >::GetType>` - Gets the value for a predicate from this cursor, or `None` if key1 is not in the map.
- `fn get1_copied(self: &Self, key1: &K1) -> Option<V>` - For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`
- `fn get1_copied_by<impl FnMut(&K1) -> Ordering>(self: &Self, predicate: impl Trait) -> Option<V>` - For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`
- `fn key0(self: &Self) -> &'l <K0 as >::GetType` - Returns the key0 corresponding to the cursor position.
- `fn iter1(self: &Self) -> impl Trait` - Borrow an ordered iterator over keys1 and values for a particular key0.
- `fn into_iter1(self: Self) -> impl Trait` - Transform this cursor into an ordered iterator over keys1 for a particular key0.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroMap2dCursor<'n, 'b, K0, K1, V>) -> bool`



