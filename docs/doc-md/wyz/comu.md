**wyz > comu**

# Module: comu

## Contents

**Structs**

- [`Address`](#address) -  A generic non-null pointer with type-system mutability tracking.
- [`Const`](#const) - A basic `const` marker.
- [`Frozen`](#frozen) - A frozen wrapper over some other `Mutability` marker.
- [`Mut`](#mut) - A basic `mut` marker.
- [`NullPtrError`](#nullptrerror) - [`Address`] cannot be constructed over null pointers.

**Traits**

- [`Mutability`](#mutability) -  Generalized mutability permissions.
- [`Referential`](#referential) - Allows an `Address` to produce an ordinary reference.
- [`SliceReferential`](#slicereferential) - Allows an `Address<M, [T]>` to produce an ordinary slice reference.

**Type Aliases**

- [`Reference`](#reference) - A generically-mutable reference.

---

## wyz::comu::Address

*Struct*

 A generic non-null pointer with type-system mutability tracking.

# Type Parameters

- `M`: The mutability permissions of the source pointer.
- `T`: The referent type of the source pointer.

**Generic Parameters:**
- M
- T

**Methods:**

- `fn as_mut<'a>(self: Self) -> Option<&'a  mut T>` - Applies `<*T>::as_mut`.
- `fn drop_in_place(self: Self)` - Applies `<*T>::drop_in_place`.
- `fn thaw(self: Self) -> Address<M, T>` - Thaws the `Address` to its original mutability permission.
- `fn copy_from<M2>(self: Self, src: Address<M2, T>, count: usize)` - Applies `<*T>::copy_from`.
- `fn copy_from_nonoverlapping<M2>(self: Self, src: Address<M2, T>, count: usize)` - Applies `<*T>::copy_from_nonoverlapping`.
- `fn write(self: Self, value: T)` - Applies `<*T>::write`.
- `fn write_volatile(self: Self, value: T)` - Applies `<*T>::write_volatile`.
- `fn write_unaligned(self: Self, value: T)` - Applies `<*T>::write_unaligned`.
- `fn replace(self: Self, src: T) -> T` - Applies `<*T>::replace`.
- `fn swap(self: Self, with: Self)` - Applies `<*T>::swap`.
- `fn to_mut(self: Self) -> *mut T` - Gets the address as a write-capable pointer.
- `fn new(addr: NonNull<T>) -> Self` - Constructs a new `Address` over some pointer value.
- `fn immut(self: Self) -> Address<Const, T>` - Permanently converts an `Address<_>` into an `Address<Const>`.
- `fn assert_mut(self: Self) -> Address<Mut, T>` - Force an `Address<Const>` to be `Address<Mut>`.
- `fn freeze(self: Self) -> Address<Frozen<M>, T>` - Freezes the `Address` so that it is read-only.
- `fn into_inner(self: Self) -> NonNull<T>` - Removes the `Address` type marker, returning the original pointer.
- `fn to_const(self: Self) -> *const T` - Gets the address as a read-only pointer.
- `fn as_ref<'a>(self: Self) -> Option<&'a T>` - Applies `<*T>::as_ref`.
- `fn cast<U>(self: Self) -> Address<M, U>` - Applies `<*T>::cast`.
- `fn offset(self: Self, count: isize) -> Self` - Applies `<*T>::offset`.
- `fn add(self: Self, count: usize) -> Self` - Applies `<*T>::add`.
- `fn sub(self: Self, count: usize) -> Self` - Applies `<*T>::sub`.
- `fn wrapping_offset(self: Self, count: isize) -> Self` - Applies `<*T>::wrapping_offset`.
- `fn wrapping_add(self: Self, count: usize) -> Self` - Applies `<*T>::wrapping_add`.
- `fn wrapping_sub(self: Self, count: usize) -> Self` - Applies `<*T>::wrapping_sub`.
- `fn offset_from(self: Self, origin: Self) -> isize` - Applies `<*T>::offset_from`.
- `fn read(self: Self) -> T` - Applies `<*T>::read`.
- `fn read_volatile(self: Self) -> T` - Applies `<*T>::read_volatile`.
- `fn read_unaligned(self: Self) -> T` - Applies `<*T>::read_unaligned`.
- `fn copy_to(self: Self, dest: Address<Mut, T>, count: usize)` - Applies `<*T>::copy_to`.
- `fn copy_to_nonoverlapping(self: Self, dest: Address<Mut, T>, count: usize)` - Applies `<*T>::copy_to_nonoverlapping`.
- `fn align_offset(self: Self, align: usize) -> usize` - Applies `<*T>::align_offset`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(elem: & mut T) -> Self`
- **TryFrom**
  - `fn try_from(elem: *mut T) -> Result<Self, <Self as >::Error>`
- **SliceReferential**
  - `fn from_raw_parts(ptr: <Self as >::ElementAddr, len: usize) -> <Self as >::Ref`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Address<M2, T2>) -> Option<cmp::Ordering>`
- **SliceReferential**
  - `fn from_raw_parts(ptr: <Self as >::ElementAddr, len: usize) -> <Self as >::Ref`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Address<M2, T2>) -> bool`
- **Referential**
  - `fn to_ref(self: Self) -> <Self as >::Ref`
  - `fn from_ref(this: <Self as >::Ref) -> Self`
- **Referential**
  - `fn to_ref(self: Self) -> <Self as >::Ref`
  - `fn from_ref(this: <Self as >::Ref) -> Self`
- **From**
  - `fn from(elem: &T) -> Self`
- **Referential**
  - `fn to_ref(self: Self) -> <Self as >::Ref`
  - `fn from_ref(this: <Self as >::Ref) -> Self`
- **TryFrom**
  - `fn try_from(elem: *const T) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **SliceReferential**
  - `fn from_raw_parts(ptr: <Self as >::ElementAddr, len: usize) -> <Self as >::Ref`



## wyz::comu::Const

*Struct*

A basic `const` marker.

**Unit Struct**

**Traits:** Copy, Mutability, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`



## wyz::comu::Frozen

*Struct*

A frozen wrapper over some other `Mutability` marker.

**Generic Parameters:**
- Inner

**Traits:** Copy, Mutability, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wyz::comu::Mut

*Struct*

A basic `mut` marker.

**Unit Struct**

**Traits:** Mutability, Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wyz::comu::Mutability

*Trait*

 Generalized mutability permissions.

This trait enables referent structures to be generic over the write permissions
of their referent data. As an example, the standard library defines `*const T`
and `*mut T` as two duplicate type families, that cannot share any logic at all.

An equivalent library implementation might be `Ptr<T, M: Mutability>`, where
shared logic can be placed in an `impl<T, M> Ptr<T, M>` block, but unique logic
(such as freezing a `Mut` pointer, or unfreezing a `Frozen<Mut>`) can be placed
in specialized `impl<T> Ptr<T, Mut>` blocks.

**Methods:**

- `CONTAINS_MUTABILITY`: Marks whether this type contains mutability permissions within it.
- `PEANO_NUMBER`: Counts the layers of `Frozen<>` wrapping around a base `Const` or `Mut`.
- `SELF`: Allow instances to be constructed generically.
- `RENDER`: One of `*const` or `*mut`.
- `freeze`: Freeze this type, wrapping it in a `const` marker that may later be
- `thaw`: Thaw a previously-frozen type, removing its `Frozen` marker and



## wyz::comu::NullPtrError

*Struct*

[`Address`] cannot be constructed over null pointers.

**Unit Struct**

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wyz::comu::Reference

*Type Alias*: `<Address<M, T> as Referential>::Ref`

A generically-mutable reference.



## wyz::comu::Referential

*Trait*

Allows an `Address` to produce an ordinary reference.

**Methods:**

- `Ref`: The created reference type. Must be one of `&T` or `&mut T`.
- `to_ref`: Converts the `Address` to a reference.
- `from_ref`: Converts a reference back into an `Address`.



## wyz::comu::SliceReferential

*Trait*

Allows an `Address<M, [T]>` to produce an ordinary slice reference.

**Methods:**

- `ElementAddr`: The type of the element pointer.
- `from_raw_parts`: Constructs an ordinary slice reference from a base-address and a length.



