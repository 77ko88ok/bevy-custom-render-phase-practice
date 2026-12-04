**bevy_ecs > entity > index_set**

# Module: entity::index_set

## Contents

**Structs**

- [`Drain`](#drain) - A draining iterator over the items of an [`EntityEquivalentIndexSet`].
- [`EntityEquivalentIndexSet`](#entityequivalentindexset) - An [`IndexSet`] pre-configured to use [`EntityHash`] hashing.
- [`IntoIter`](#intoiter) - Owning iterator over the items of an [`EntityEquivalentIndexSet`].
- [`Iter`](#iter) - An iterator over the items of an [`EntityEquivalentIndexSet`].
- [`Slice`](#slice) - A dynamically-sized slice of values in an [`EntityEquivalentIndexSet`].

**Type Aliases**

- [`EntityIndexSet`](#entityindexset) - An [`IndexSet`] pre-configured to use [`EntityHash`] hashing with an [`Entity`].

---

## bevy_ecs::entity::index_set::Drain

*Struct*

A draining iterator over the items of an [`EntityEquivalentIndexSet`].

This struct is created by the [`drain`] method on [`EntityEquivalentIndexSet`]. See its documentation for more.

[`drain`]: EntityEquivalentIndexSet::drain

**Generic Parameters:**
- 'a
- K
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_drain_unchecked<S>(drain: set::Drain<'a, K>) -> Drain<'a, K, S>` - Constructs a [`Drain<'a, S>`] from a [`set::Drain<'a>`] unsafely.
- `fn into_inner(self: Self) -> set::Drain<'a, K>` - Returns the inner [`Drain`](set::Drain).
- `fn as_slice(self: &Self) -> &Slice<K>` - Returns a slice of the remaining entries in the iterator.$

**Traits:** FusedIterator, EntitySetIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn collect<C>(self: Self) -> C`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ecs::entity::index_set::EntityEquivalentIndexSet

*Struct*

An [`IndexSet`] pre-configured to use [`EntityHash`] hashing.

**Generic Parameters:**
- K

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates an empty `EntityEquivalentIndexSet`.
- `fn with_capacity(n: usize) -> Self` - Creates an empty `EntityEquivalentIndexSet` with the specified capacity.
- `fn from_index_set(set: IndexSet<K, EntityHash>) -> Self` - Constructs an `EntityIndexSet` from an [`IndexSet`].
- `fn into_inner(self: Self) -> IndexSet<K, EntityHash>` - Returns the inner [`IndexSet`].
- `fn as_slice(self: &Self) -> &Slice<K>` - Returns a slice of all the values in the set.
- `fn drain<R>(self: & mut Self, range: R) -> Drain<K>` - Clears the `IndexSet` in the given index range, returning those values
- `fn get_range<R>(self: &Self, range: R) -> Option<&Slice<K>>` - Returns a slice of values in the given range of indices.
- `fn iter(self: &Self) -> Iter<K>` - Return an iterator over the values of the set, in their order.
- `fn into_boxed_slice(self: Self) -> Box<Slice<K>>` - Converts into a boxed slice of all the values in the set.

**Traits:** Eq

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, key: RangeFull) -> &<Self as >::Output`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Index**
  - `fn index(self: &Self, key: RangeInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeTo<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeToInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: usize) -> &K`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **From**
  - `fn from(value: [K; N]) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &EntityEquivalentIndexSet<K>) -> bool`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **FromIterator**
  - `fn from_iter<I>(iterable: I) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **PartialEq**
  - `fn eq(self: &Self, other: &IndexSet<K, S2>) -> bool`
- **Index**
  - `fn index(self: &Self, key: (Bound<usize>, Bound<usize>)) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: Range<usize>) -> &<Self as >::Output`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Index**
  - `fn index(self: &Self, key: RangeFrom<usize>) -> &<Self as >::Output`



## bevy_ecs::entity::index_set::EntityIndexSet

*Type Alias*: `EntityEquivalentIndexSet<super::Entity>`

An [`IndexSet`] pre-configured to use [`EntityHash`] hashing with an [`Entity`].



## bevy_ecs::entity::index_set::IntoIter

*Struct*

Owning iterator over the items of an [`EntityEquivalentIndexSet`].

This struct is created by the [`into_iter`] method on [`EntityEquivalentIndexSet`] (provided by the [`IntoIterator`] trait). See its documentation for more.

[`into_iter`]: EntityEquivalentIndexSet::into_iter

**Generic Parameters:**
- K
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_into_iter_unchecked<S>(into_iter: set::IntoIter<K>) -> IntoIter<K, S>` - Constructs a [`IntoIter<S>`] from a [`set::IntoIter`] unsafely.
- `fn into_inner(self: Self) -> set::IntoIter<K>` - Returns the inner [`IntoIter`](set::IntoIter).
- `fn as_slice(self: &Self) -> &Slice<K>` - Returns a slice of the remaining entries in the iterator.

**Traits:** FusedIterator, EntitySetIterator, ExactSizeIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn collect<C>(self: Self) -> C`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ecs::entity::index_set::Iter

*Struct*

An iterator over the items of an [`EntityEquivalentIndexSet`].

This struct is created by the [`iter`] method on [`EntityEquivalentIndexSet`]. See its documentation for more.

[`iter`]: EntityEquivalentIndexSet::iter

**Generic Parameters:**
- 'a
- K
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_iter_unchecked<S>(iter: set::Iter<'a, K>) -> Iter<'a, K, S>` - Constructs a [`Iter<'a, S>`] from a [`set::Iter<'a>`] unsafely.
- `fn into_inner(self: Self) -> set::Iter<'a, K>` - Returns the inner [`Iter`](set::Iter).
- `fn as_slice(self: &Self) -> &Slice<K>` - Returns a slice of the remaining entries in the iterator.

**Traits:** ExactSizeIterator, FusedIterator, EntitySetIterator

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn collect<C>(self: Self) -> C`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::entity::index_set::Slice

*Struct*

A dynamically-sized slice of values in an [`EntityEquivalentIndexSet`].

Equivalent to an [`indexmap::set::Slice<V>`] whose source [`IndexSet`]
uses [`EntityHash`].

**Generic Parameters:**
- K
- S

**Tuple Struct**: `()`

**Methods:**

- `fn new<'a>() -> &'a Self` - Returns an empty slice.
- `fn from_slice_unchecked(slice: &set::Slice<K>) -> &Self` - Constructs a [`entity::index_set::Slice`] from a [`indexmap::set::Slice`] unsafely.
- `fn from_slice_unchecked_mut(slice: & mut set::Slice<K>) -> & mut Self` - Constructs a [`entity::index_set::Slice`] from a [`indexmap::set::Slice`] unsafely.
- `fn as_inner(self: &Self) -> &set::Slice<K>` - Casts `self` to the inner slice.
- `fn from_boxed_slice_unchecked(slice: Box<set::Slice<K>>) -> Box<Self>` - Constructs a boxed [`entity::index_set::Slice`] from a boxed [`indexmap::set::Slice`] unsafely.
- `fn as_boxed_inner(self: &Box<Self>) -> &Box<set::Slice<K>>` - Casts a reference to `self` to the inner slice.
- `fn into_boxed_inner(self: Box<Self>) -> Box<set::Slice<K>>` - Casts `self` to the inner slice.
- `fn get_range<R>(self: &Self, range: R) -> Option<&Self>` - Returns a slice of values in the given range of indices.
- `fn split_at(self: &Self, index: usize) -> (&Self, &Self)` - Divides one slice into two at an index.
- `fn split_first(self: &Self) -> Option<(&K, &Self)>` - Returns the first value and the rest of the slice,
- `fn split_last(self: &Self) -> Option<(&K, &Self)>` - Returns the last value and the rest of the slice,
- `fn iter(self: &Self) -> Iter<K>` - Return an iterator over the values of the set slice.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Index**
  - `fn index(self: &Self, key: (Bound<usize>, Bound<usize>)) -> &Self`
- **Index**
  - `fn index(self: &Self, key: Range<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeFrom<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeFull) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeInclusive<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeTo<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeToInclusive<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: usize) -> &K`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



