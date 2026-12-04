**bevy_ecs > entity > entity_set**

# Module: entity::entity_set

## Contents

**Structs**

- [`UniqueEntityIter`](#uniqueentityiter) - An iterator that yields unique entities.

**Traits**

- [`ContainsEntity`](#containsentity) - A trait for types that contain an [`Entity`].
- [`EntityEquivalent`](#entityequivalent) - A trait for types that represent an [`Entity`].
- [`EntitySet`](#entityset) - A set of unique entities.
- [`EntitySetIterator`](#entitysetiterator) - An iterator over a set of unique entities.
- [`FromEntitySetIterator`](#fromentitysetiterator) - Conversion from an `EntitySetIterator`.

---

## bevy_ecs::entity::entity_set::ContainsEntity

*Trait*

A trait for types that contain an [`Entity`].

This trait behaves similarly to `Borrow<Entity>`, but yielding `Entity` directly.

It should only be implemented when:
- Retrieving the [`Entity`] is a simple operation.
- The [`Entity`] contained by the type is unambiguous.

**Methods:**

- `entity`: Returns the contained entity.



## bevy_ecs::entity::entity_set::EntityEquivalent

*Trait*

A trait for types that represent an [`Entity`].

Comparison trait behavior between an [`EntityEquivalent`] type and its underlying entity will match.
This property includes [`PartialEq`], [`Eq`], [`PartialOrd`], [`Ord`] and [`Hash`],
and remains even after [`Clone`] and/or [`Borrow`] calls.

# Safety
Any [`PartialEq`], [`Eq`], [`PartialOrd`], and [`Ord`] impls must evaluate the same for `Self` and
its underlying entity.
`x.entity() == y.entity()` must be equivalent to `x == y`.

The above equivalence must also hold through and between calls to any [`Clone`] and
[`Borrow`]/[`BorrowMut`] impls in place of [`entity()`].

The result of [`entity()`] must be unaffected by any interior mutability.

The aforementioned properties imply determinism in both [`entity()`] calls
and comparison trait behavior.

All [`Hash`] impls except that for [`Entity`] must delegate to the [`Hash`] impl of
another [`EntityEquivalent`] type. All conversions to the delegatee within the [`Hash`] impl must
follow [`entity()`] equivalence.

It should be noted that [`Hash`] is *not* a comparison trait, and with [`Hash::hash`] being forcibly
generic over all [`Hasher`]s, **cannot** guarantee determinism or uniqueness of any final hash values
on its own.
To obtain hash values forming the same total order as [`Entity`], any [`Hasher`] used must be
deterministic and concerning [`Entity`], collisionless.
Standard library hash collections handle collisions with an [`Eq`] fallback, but do not account for
determinism when [`BuildHasher`] is unspecified.

[`Hash`]: core::hash::Hash
[`Hasher`]: core::hash::Hasher
[`Borrow`]: core::borrow::Borrow
[`BorrowMut`]: core::borrow::BorrowMut
[`entity()`]: ContainsEntity::entity



## bevy_ecs::entity::entity_set::EntitySet

*Trait*

A set of unique entities.

Any element returned by [`Self::IntoIter`] will compare non-equal to every other element in the iterator.
As a consequence, [`into_iter()`] on `EntitySet` will always produce another `EntitySet`.

Implementing this trait allows for unique query iteration over a list of entities.
See [`iter_many_unique`] and [`iter_many_unique_mut`].

Note that there is no guarantee of the [`IntoIterator`] impl being deterministic,
it might return different iterators when called multiple times.
Neither is there a guarantee that the comparison trait impls of `EntitySet` match that
of the respective [`EntitySetIterator`] (or of a [`Vec`] collected from its elements).

[`Self::IntoIter`]: IntoIterator::IntoIter
[`into_iter()`]: IntoIterator::into_iter
[`iter_many_unique`]: crate::system::Query::iter_many_unique
[`iter_many_unique_mut`]: crate::system::Query::iter_many_unique_mut
[`Vec`]: alloc::vec::Vec



## bevy_ecs::entity::entity_set::EntitySetIterator

*Trait*

An iterator over a set of unique entities.

Every `EntitySetIterator` is also [`EntitySet`].

# Safety

`x != y` must hold for any 2 elements returned by the iterator.
This is always true for iterators that cannot return more than one element.

**Methods:**

- `collect_set`: Transforms an `EntitySetIterator` into a collection.



## bevy_ecs::entity::entity_set::FromEntitySetIterator

*Trait*

Conversion from an `EntitySetIterator`.

Some collections, while they can be constructed from plain iterators,
benefit strongly from the additional uniqueness guarantee [`EntitySetIterator`] offers.
Mirroring [`Iterator::collect`]/[`FromIterator::from_iter`], [`EntitySetIterator::collect_set`] and
`FromEntitySetIterator::from_entity_set_iter` can be used for construction.

See also: [`EntitySet`].

**Methods:**

- `from_entity_set_iter`: Creates a value from an [`EntitySetIterator`].



## bevy_ecs::entity::entity_set::UniqueEntityIter

*Struct*

An iterator that yields unique entities.

This wrapper can provide an [`EntitySetIterator`] implementation when an instance of `I` is known to uphold uniqueness.

**Generic Parameters:**
- I

**Methods:**

- `fn from_iter_unchecked(iter: I) -> Self` - Constructs a [`UniqueEntityIter`] from an iterator unsafely.
- `fn from_iter_ref_unchecked(iter: &I) -> &Self` - Constructs a [`UniqueEntityIter`] from an iterator unsafely.
- `fn from_iter_mut_unchecked(iter: & mut I) -> & mut Self` - Constructs a [`UniqueEntityIter`] from an iterator unsafely.
- `fn into_inner(self: Self) -> I` - Returns the inner `I`.
- `fn as_inner(self: &Self) -> &I` - Returns a reference to the inner `I`.
- `fn as_mut_inner(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner `I`.
- `fn as_slice(self: &Self) -> &UniqueEntityEquivalentSlice<T>` - Returns the remaining items of this iterator as a slice.
- `fn as_mut_slice(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>` - Returns the remaining items of this iterator as a mutable slice.
- `fn from_entity_set_iter(iter: I) -> Self` - Constructs a `UniqueEntityIter` from an [`EntitySetIterator`].
- `fn as_slice(self: &Self) -> &UniqueEntityEquivalentSlice<T>` - Returns an immutable slice of all elements that have not been yielded
- `fn as_mut_slice(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>` - Returns a mutable slice of all elements that have not been yielded yet.
- `fn as_slice(self: &Self) -> &'a UniqueEntityEquivalentSlice<T>` - Views the underlying data as a subslice of the original data.
- `fn into_slice(self: Self) -> &'a  mut UniqueEntityEquivalentSlice<T>` - Views the underlying data as a mutable subslice of the original data.
- `fn as_slice(self: &Self) -> &UniqueEntityEquivalentSlice<T>` - Views the underlying data as a subslice of the original data.
- `fn as_slice(self: &Self) -> &UniqueEntityEquivalentSlice<T>` - Returns the remaining items of this iterator as a slice.

**Traits:** FusedIterator, EntitySetIterator, ExactSizeIterator

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &[T]`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn for_each<F>(self: Self, f: F)`
  - `fn collect<B>(self: Self) -> B`
  - `fn partition<B, F>(self: Self, f: F) -> (B, B)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
  - `fn reduce<F>(self: Self, f: F) -> Option<<Self as >::Item>`
  - `fn all<F>(self: & mut Self, f: F) -> bool`
  - `fn any<F>(self: & mut Self, f: F) -> bool`
  - `fn find<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
  - `fn find_map<B, F>(self: & mut Self, f: F) -> Option<B>`
  - `fn position<P>(self: & mut Self, predicate: P) -> Option<usize>`
  - `fn max(self: Self) -> Option<<Self as >::Item>`
  - `fn min(self: Self) -> Option<<Self as >::Item>`
  - `fn max_by_key<B, F>(self: Self, f: F) -> Option<<Self as >::Item>`
  - `fn max_by<F>(self: Self, compare: F) -> Option<<Self as >::Item>`
  - `fn min_by_key<B, F>(self: Self, f: F) -> Option<<Self as >::Item>`
  - `fn min_by<F>(self: Self, compare: F) -> Option<<Self as >::Item>`
  - `fn sum<S>(self: Self) -> S`
  - `fn product<P>(self: Self) -> P`
  - `fn cmp<O>(self: Self, other: O) -> Ordering`
  - `fn partial_cmp<O>(self: Self, other: O) -> Option<Ordering>`
  - `fn eq<O>(self: Self, other: O) -> bool`
  - `fn lt<O>(self: Self, other: O) -> bool`
  - `fn le<O>(self: Self, other: O) -> bool`
  - `fn gt<O>(self: Self, other: O) -> bool`
  - `fn ge<O>(self: Self, other: O) -> bool`
  - `fn is_sorted(self: Self) -> bool`
  - `fn is_sorted_by<F>(self: Self, compare: F) -> bool`
  - `fn is_sorted_by_key<F, K>(self: Self, f: F) -> bool`
- **AsRef**
  - `fn as_ref(self: &Self) -> &UniqueEntityEquivalentSlice<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, init: B, f: F) -> B`
  - `fn rfind<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`



