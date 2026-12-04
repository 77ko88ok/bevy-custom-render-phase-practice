**zerovec > varzerovec > owned**

# Module: varzerovec::owned

## Contents

**Structs**

- [`VarZeroVecOwned`](#varzerovecowned) - A fully-owned [`VarZeroVec`]. This type has no lifetime but has the same

---

## zerovec::varzerovec::owned::VarZeroVecOwned

*Struct*

A fully-owned [`VarZeroVec`]. This type has no lifetime but has the same
internal buffer representation of [`VarZeroVec`], making it cheaply convertible to
[`VarZeroVec`] and [`VarZeroSlice`].

The `F` type parameter is a [`VarZeroVecFormat`] (see its docs for more details), which can be used to select the
precise format of the backing buffer with various size and performance tradeoffs. It defaults to [`Index16`].

✨ *Enabled with the `alloc` Cargo feature.*

**Generic Parameters:**
- T
- F

**Methods:**

- `fn new() -> Self` - Construct an empty [`VarZeroVecOwned`]
- `fn from_slice(slice: &VarZeroSlice<T, F>) -> Self` - Construct a [`VarZeroVecOwned`] from a [`VarZeroSlice`] by cloning the internal data
- `fn try_from_elements<A>(elements: &[A]) -> Result<Self, &'static str>` - Construct a [`VarZeroVecOwned`] from a list of elements
- `fn as_slice(self: &Self) -> &VarZeroSlice<T, F>` - Obtain this `VarZeroVec` as a [`VarZeroSlice`]
- `fn as_varzerovec<'a>(self: &'a Self) -> VarZeroVec<'a, T, F>` - Get this [`VarZeroVecOwned`] as a borrowed [`VarZeroVec`]
- `fn clear(self: & mut Self)` - Empty the vector
- `fn into_bytes(self: Self) -> Vec<u8>` - Consume this vector and return the backing buffer
- `fn push<A>(self: & mut Self, element: &A)` - Insert an element at the end of this vector
- `fn insert<A>(self: & mut Self, index: usize, element: &A)` - Insert an element at index `idx`
- `fn remove(self: & mut Self, index: usize)` - Remove the element at index `idx`
- `fn replace<A>(self: & mut Self, index: usize, element: &A)` - Replace the element at index `idx` with another

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &VarZeroSlice<T, F>`
- **PartialEq**
  - `fn eq(self: &Self, other: &&[A]) -> bool`
- **From**
  - `fn from(other: &'a VarZeroSlice<T, F>) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(other: VarZeroVec<'a, T, F>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



