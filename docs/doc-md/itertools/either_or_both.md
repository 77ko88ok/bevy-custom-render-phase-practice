**itertools > either_or_both**

# Module: either_or_both

## Contents

**Enums**

- [`EitherOrBoth`](#eitherorboth) - Value that either holds a single A or B, or both.

---

## itertools::either_or_both::EitherOrBoth

*Enum*

Value that either holds a single A or B, or both.

**Generic Parameters:**
- A
- B

**Variants:**
- `Both(A, B)` - Both values are present.
- `Left(A)` - Only the left value of type `A` is present.
- `Right(B)` - Only the right value of type `B` is present.

**Methods:**

- `fn reduce<F>(self: Self, f: F) -> T` - Return either value of left, right, or apply a function `f` to both values if both are present.
- `fn has_left(self: &Self) -> bool` - If `Left`, or `Both`, return true. Otherwise, return false.
- `fn has_right(self: &Self) -> bool` - If `Right`, or `Both`, return true, otherwise, return false.
- `fn is_left(self: &Self) -> bool` - If `Left`, return true. Otherwise, return false.
- `fn is_right(self: &Self) -> bool` - If `Right`, return true. Otherwise, return false.
- `fn is_both(self: &Self) -> bool` - If `Both`, return true. Otherwise, return false.
- `fn left(self: Self) -> Option<A>` - If `Left`, or `Both`, return `Some` with the left value. Otherwise, return `None`.
- `fn right(self: Self) -> Option<B>` - If `Right`, or `Both`, return `Some` with the right value. Otherwise, return `None`.
- `fn left_and_right(self: Self) -> (Option<A>, Option<B>)` - Return tuple of options corresponding to the left and right value respectively
- `fn just_left(self: Self) -> Option<A>` - If `Left`, return `Some` with the left value. If `Right` or `Both`, return `None`.
- `fn just_right(self: Self) -> Option<B>` - If `Right`, return `Some` with the right value. If `Left` or `Both`, return `None`.
- `fn both(self: Self) -> Option<(A, B)>` - If `Both`, return `Some` containing the left and right values. Otherwise, return `None`.
- `fn into_left(self: Self) -> A` - If `Left` or `Both`, return the left value. Otherwise, convert the right value and return it.
- `fn into_right(self: Self) -> B` - If `Right` or `Both`, return the right value. Otherwise, convert the left value and return it.
- `fn as_ref(self: &Self) -> EitherOrBoth<&A, &B>` - Converts from `&EitherOrBoth<A, B>` to `EitherOrBoth<&A, &B>`.
- `fn as_mut(self: & mut Self) -> EitherOrBoth<& mut A, & mut B>` - Converts from `&mut EitherOrBoth<A, B>` to `EitherOrBoth<&mut A, &mut B>`.
- `fn as_deref(self: &Self) -> EitherOrBoth<&<A as >::Target, &<B as >::Target>` - Converts from `&EitherOrBoth<A, B>` to `EitherOrBoth<&_, &_>` using the [`Deref`] trait.
- `fn as_deref_mut(self: & mut Self) -> EitherOrBoth<& mut <A as >::Target, & mut <B as >::Target>` - Converts from `&mut EitherOrBoth<A, B>` to `EitherOrBoth<&mut _, &mut _>` using the [`DerefMut`] trait.
- `fn flip(self: Self) -> EitherOrBoth<B, A>` - Convert `EitherOrBoth<A, B>` to `EitherOrBoth<B, A>`.
- `fn map_left<F, M>(self: Self, f: F) -> EitherOrBoth<M, B>` - Apply the function `f` on the value `a` in `Left(a)` or `Both(a, b)` variants. If it is
- `fn map_right<F, M>(self: Self, f: F) -> EitherOrBoth<A, M>` - Apply the function `f` on the value `b` in `Right(b)` or `Both(a, b)` variants.
- `fn map_any<F, L, G, R>(self: Self, f: F, g: G) -> EitherOrBoth<L, R>` - Apply the functions `f` and `g` on the value `a` and `b` respectively;
- `fn left_and_then<F, L>(self: Self, f: F) -> EitherOrBoth<L, B>` - Apply the function `f` on the value `a` in `Left(a)` or `Both(a, _)` variants if it is
- `fn right_and_then<F, R>(self: Self, f: F) -> EitherOrBoth<A, R>` - Apply the function `f` on the value `b`
- `fn or(self: Self, l: A, r: B) -> (A, B)` - Returns a tuple consisting of the `l` and `r` in `Both(l, r)`, if present.
- `fn or_default(self: Self) -> (A, B)` - Returns a tuple consisting of the `l` and `r` in `Both(l, r)`, if present.
- `fn or_else<L, R>(self: Self, l: L, r: R) -> (A, B)` - Returns a tuple consisting of the `l` and `r` in `Both(l, r)`, if present.
- `fn left_or_insert(self: & mut Self, val: A) -> & mut A` - Returns a mutable reference to the left value. If the left value is not present,
- `fn right_or_insert(self: & mut Self, val: B) -> & mut B` - Returns a mutable reference to the right value. If the right value is not present,
- `fn left_or_insert_with<F>(self: & mut Self, f: F) -> & mut A` - If the left value is not present, replace it the value computed by the closure `f`.
- `fn right_or_insert_with<F>(self: & mut Self, f: F) -> & mut B` - If the right value is not present, replace it the value computed by the closure `f`.
- `fn insert_left(self: & mut Self, val: A) -> & mut A` - Sets the `left` value of this instance, and returns a mutable reference to it.
- `fn insert_right(self: & mut Self, val: B) -> & mut B` - Sets the `right` value of this instance, and returns a mutable reference to it.
- `fn insert_both(self: & mut Self, left: A, right: B) -> (& mut A, & mut B)` - Set `self` to `Both(..)`, containing the specified left and right values,

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(either: Either<A, B>) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



