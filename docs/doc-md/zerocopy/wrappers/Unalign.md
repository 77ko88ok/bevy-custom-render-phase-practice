**zerocopy > wrappers > Unalign**

# Module: wrappers::Unalign

## Contents

**Functions**

- [`deref_mut_unchecked`](#deref_mut_unchecked) - Returns a mutable reference to the wrapped `T` without checking
- [`deref_unchecked`](#deref_unchecked) - Returns a reference to the wrapped `T` without checking alignment.
- [`get`](#get) - Gets a copy of the inner `T`.
- [`get_mut_ptr`](#get_mut_ptr) - Gets an unaligned mutable raw pointer to the inner `T`.
- [`into_inner`](#into_inner) - Consumes `self`, returning the inner `T`.
- [`try_deref`](#try_deref) - Attempts to return a reference to the wrapped `T`, failing if `self` is
- [`try_deref_mut`](#try_deref_mut) - Attempts to return a mutable reference to the wrapped `T`, failing if
- [`update`](#update) - Updates the inner `T` by calling a function on it.

---

## zerocopy::wrappers::Unalign::deref_mut_unchecked

*Function*

Returns a mutable reference to the wrapped `T` without checking
alignment.

If `T: Unaligned`, then `Unalign<T>` implements[ `DerefMut`], and
callers may prefer [`DerefMut::deref_mut`], which is safe.

# Safety

The caller must guarantee that `self` satisfies `align_of::<T>()`.

```rust
fn deref_mut_unchecked(self: & mut Self) -> & mut T
```



## zerocopy::wrappers::Unalign::deref_unchecked

*Function*

Returns a reference to the wrapped `T` without checking alignment.

If `T: Unaligned`, then `Unalign<T>` implements[ `Deref`], and callers
may prefer [`Deref::deref`], which is safe.

# Safety

The caller must guarantee that `self` satisfies `align_of::<T>()`.

```rust
fn deref_unchecked(self: &Self) -> &T
```



## zerocopy::wrappers::Unalign::get

*Function*

Gets a copy of the inner `T`.

```rust
fn get(self: &Self) -> T
```



## zerocopy::wrappers::Unalign::get_mut_ptr

*Function*

Gets an unaligned mutable raw pointer to the inner `T`.

# Safety

The returned raw pointer is not necessarily aligned to
`align_of::<T>()`. Most functions which operate on raw pointers require
those pointers to be aligned, so calling those functions with the result
of `get_ptr` will result in undefined behavior if alignment is not
guaranteed using some out-of-band mechanism. In general, the only
functions which are safe to call with this pointer are those which are
explicitly documented as being sound to use with an unaligned pointer,
such as [`read_unaligned`].

[`read_unaligned`]: core::ptr::read_unaligned

```rust
fn get_mut_ptr(self: & mut Self) -> *mut T
```



## zerocopy::wrappers::Unalign::into_inner

*Function*

Consumes `self`, returning the inner `T`.

```rust
fn into_inner(self: Self) -> T
```



## zerocopy::wrappers::Unalign::try_deref

*Function*

Attempts to return a reference to the wrapped `T`, failing if `self` is
not properly aligned.

If `self` does not satisfy `align_of::<T>()`, then `try_deref` returns
`Err`.

If `T: Unaligned`, then `Unalign<T>` implements [`Deref`], and callers
may prefer [`Deref::deref`], which is infallible.

```rust
fn try_deref(self: &Self) -> Result<&T, AlignmentError<&Self, T>>
```



## zerocopy::wrappers::Unalign::try_deref_mut

*Function*

Attempts to return a mutable reference to the wrapped `T`, failing if
`self` is not properly aligned.

If `self` does not satisfy `align_of::<T>()`, then `try_deref` returns
`Err`.

If `T: Unaligned`, then `Unalign<T>` implements [`DerefMut`], and
callers may prefer [`DerefMut::deref_mut`], which is infallible.

```rust
fn try_deref_mut(self: & mut Self) -> Result<& mut T, AlignmentError<& mut Self, T>>
```



## zerocopy::wrappers::Unalign::update

*Function*

Updates the inner `T` by calling a function on it.

If [`T: Unaligned`], then `Unalign<T>` implements [`DerefMut`], and that
impl should be preferred over this method when performing updates, as it
will usually be faster and more ergonomic.

For large types, this method may be expensive, as it requires copying
`2 * size_of::<T>()` bytes. \[1\]

\[1\] Since the inner `T` may not be aligned, it would not be sound to
invoke `f` on it directly. Instead, `update` moves it into a
properly-aligned location in the local stack frame, calls `f` on it, and
then moves it back to its original location in `self`.

[`T: Unaligned`]: Unaligned

```rust
fn update<O, F>(self: & mut Self, f: F) -> O
```



