**zerocopy > wrappers > read_only_def**

# Module: wrappers::read_only_def

## Contents

**Structs**

- [`ReadOnly`](#readonly) - A read-only wrapper.

---

## zerocopy::wrappers::read_only_def::ReadOnly

*Struct*

A read-only wrapper.

A `ReadOnly<T>` disables any interior mutability in `T`, ensuring that
a `&ReadOnly<T>` is genuinely read-only. Thus, `ReadOnly<T>` is
[`Immutable`] regardless of whether `T` is.

Note that `&mut ReadOnly<T>` still permits mutation – the read-only
property only applies to shared references.

`ReadOnly<T>` implements [`Copy`] and [`Clone`] when `T: Copy`. Cloning
copies the value without calling `T::clone`. Trait implementations that
expose or operate on a shared reference to `T` require `T: Immutable`.
Constructing a wrapper or accessing its contents through [`AsMut`]
does not require `T: Immutable`.

[`Immutable`]: crate::Immutable

**Generic Parameters:**
- T

**Methods:**

- `fn new(t: T) -> ReadOnly<T>` - Creates a new `ReadOnly`.
- `fn into_inner(r: ReadOnly<T>) -> T` - Returns the inner value.

**Traits:** Copy, Unaligned, FromBytes, KnownLayout, FromZeros, Immutable, Eq, TryFromBytes, IntoBytes

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Borrow**
  - `fn borrow(self: &Self) -> &T`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **LowerExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **UpperExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(t: T) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



