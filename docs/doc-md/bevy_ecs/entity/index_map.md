**bevy_ecs > entity > index_map**

# Module: entity::index_map

## Contents

**Structs**

- [`Drain`](#drain) - A draining iterator over the entries of an [`EntityEquivalentIndexMap`].
- [`EntityEquivalentIndexMap`](#entityequivalentindexmap) - A [`IndexMap`] pre-configured to use [`EntityHash`] hashing.
- [`IntoIter`](#intoiter) - An owning iterator over the entries of an [`IndexMap`].
- [`IntoKeys`](#intokeys) - An owning iterator over the keys of an [`EntityEquivalentIndexMap`].
- [`Iter`](#iter) - An iterator over the entries of an [`EntityEquivalentIndexMap`].
- [`IterMut`](#itermut) - A mutable iterator over the entries of an [`EntityEquivalentIndexMap`].
- [`Keys`](#keys) - An iterator over the keys of an [`EntityEquivalentIndexMap`].
- [`Slice`](#slice) - A dynamically-sized slice of key-value pairs in an [`EntityEquivalentIndexMap`].

**Type Aliases**

- [`EntityIndexMap`](#entityindexmap) - An [`IndexMap`] pre-configured to use [`EntityHash`] hashing with an [`Entity`].

---

## bevy_ecs::entity::index_map::Drain

*Struct*

A draining iterator over the entries of an [`EntityEquivalentIndexMap`].

This `struct` is created by the [`EntityEquivalentIndexMap::drain`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_drain_unchecked<S>(drain: map::Drain<'a, K, V>) -> Drain<'a, K, V, S>` - Constructs a [`Drain<'a, V, S>`] from a [`map::Drain<'a, V>`] unsafely.
- `fn into_inner(self: Self) -> map::Drain<'a, K, V>` - Returns the inner [`Drain`](indexmap::map::Drain).
- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of the remaining entries in the iterator.

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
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



## bevy_ecs::entity::index_map::EntityEquivalentIndexMap

*Struct*

A [`IndexMap`] pre-configured to use [`EntityHash`] hashing.

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates an empty `EntityEquivalentIndexMap`.
- `fn with_capacity(n: usize) -> Self` - Creates an empty `EntityEquivalentIndexMap` with the specified capacity.
- `fn from_index_map(set: IndexMap<K, V, EntityHash>) -> Self` - Constructs an `EntityIndexMap` from an [`IndexMap`].
- `fn into_inner(self: Self) -> IndexMap<K, V, EntityHash>` - Returns the inner [`IndexMap`].
- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of all the key-value pairs in the map.
- `fn as_mut_slice(self: & mut Self) -> & mut Slice<K, V>` - Returns a mutable slice of all the key-value pairs in the map.
- `fn into_boxed_slice(self: Self) -> Box<Slice<K, V>>` - Converts into a boxed slice of all the key-value pairs in the map.
- `fn get_range<R>(self: &Self, range: R) -> Option<&Slice<K, V>>` - Returns a slice of key-value pairs in the given range of indices.
- `fn get_range_mut<R>(self: & mut Self, range: R) -> Option<& mut Slice<K, V>>` - Returns a mutable slice of key-value pairs in the given range of indices.
- `fn iter(self: &Self) -> Iter<K, V>` - Return an iterator over the key-value pairs of the map, in their order.
- `fn iter_mut(self: & mut Self) -> IterMut<K, V>` - Return a mutable iterator over the key-value pairs of the map, in their order.
- `fn drain<R>(self: & mut Self, range: R) -> Drain<K, V>` - Clears the `IndexMap` in the given index range, returning those
- `fn keys(self: &Self) -> Keys<K, V>` - Return an iterator over the keys of the map, in their order.
- `fn into_keys(self: Self) -> IntoKeys<K, V>` - Return an owning iterator over the keys of the map, in their order.

**Traits:** Eq

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Index**
  - `fn index(self: &Self, key: RangeToInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: usize) -> &V`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: Range<usize>) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeInclusive<usize>) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: usize) -> & mut V`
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
- **PartialEq**
  - `fn eq(self: &Self, other: &IndexMap<K, V2, S2>) -> bool`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **From**
  - `fn from(value: [(K, V); N]) -> Self`
- **Index**
  - `fn index(self: &Self, key: (Bound<usize>, Bound<usize>)) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: Range<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeFrom<usize>) -> &<Self as >::Output`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Index**
  - `fn index(self: &Self, key: RangeTo<usize>) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: &Q) -> & mut V`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFrom<usize>) -> & mut <Self as >::Output`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeTo<usize>) -> & mut <Self as >::Output`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &EntityEquivalentIndexMap<K, V2>) -> bool`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **FromIterator**
  - `fn from_iter<I>(iterable: I) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Index**
  - `fn index(self: &Self, key: RangeInclusive<usize>) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: (Bound<usize>, Bound<usize>)) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFull) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeToInclusive<usize>) -> & mut <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Index**
  - `fn index(self: &Self, key: RangeFull) -> &<Self as >::Output`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`



## bevy_ecs::entity::index_map::EntityIndexMap

*Type Alias*: `EntityEquivalentIndexMap<super::Entity, V>`

An [`IndexMap`] pre-configured to use [`EntityHash`] hashing with an [`Entity`].



## bevy_ecs::entity::index_map::IntoIter

*Struct*

An owning iterator over the entries of an [`IndexMap`].

This `struct` is created by the [`IndexMap::into_iter`] method
(provided by the [`IntoIterator`] trait). See its documentation for more.

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_into_iter_unchecked<S>(into_iter: map::IntoIter<K, V>) -> IntoIter<K, V, S>` - Constructs a [`IntoIter<V, S>`] from a [`map::IntoIter<V>`] unsafely.
- `fn into_inner(self: Self) -> map::IntoIter<K, V>` - Returns the inner [`IntoIter`](map::IntoIter).
- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of the remaining entries in the iterator.
- `fn as_mut_slice(self: & mut Self) -> & mut Slice<K, V>` - Returns a mutable slice of the remaining entries in the iterator.

**Traits:** FusedIterator, ExactSizeIterator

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::entity::index_map::IntoKeys

*Struct*

An owning iterator over the keys of an [`EntityEquivalentIndexMap`].

This `struct` is created by the [`EntityEquivalentIndexMap::into_keys`] method.
See its documentation for more.

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_into_keys_unchecked<S>(into_keys: map::IntoKeys<K, V>) -> IntoKeys<K, V, S>` - Constructs a [`IntoKeys<V, S>`] from a [`map::IntoKeys<V>`] unsafely.
- `fn into_inner(self: Self) -> map::IntoKeys<K, V>` - Returns the inner [`IntoKeys`](map::IntoKeys).

**Traits:** ExactSizeIterator, EntitySetIterator, FusedIterator

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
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
- **Default**
  - `fn default() -> Self`



## bevy_ecs::entity::index_map::Iter

*Struct*

An iterator over the entries of an [`EntityEquivalentIndexMap`].

This `struct` is created by the [`EntityEquivalentIndexMap::iter`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_iter_unchecked<S>(iter: map::Iter<'a, K, V>) -> Iter<'a, K, V, S>` - Constructs a [`Iter<'a, V, S>`] from a [`map::Iter<'a, V>`] unsafely.
- `fn into_inner(self: Self) -> map::Iter<'a, K, V>` - Returns the inner [`Iter`](map::Iter).
- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of the remaining entries in the iterator.

**Traits:** FusedIterator, ExactSizeIterator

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::entity::index_map::IterMut

*Struct*

A mutable iterator over the entries of an [`EntityEquivalentIndexMap`].

This `struct` is created by the [`EntityEquivalentIndexMap::iter_mut`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_iter_mut_unchecked<S>(iter_mut: map::IterMut<'a, K, V>) -> IterMut<'a, K, V, S>` - Constructs a [`IterMut<'a, V, S>`] from a [`map::IterMut<'a, V>`] unsafely.
- `fn into_inner(self: Self) -> map::IterMut<'a, K, V>` - Returns the inner [`IterMut`](map::IterMut).
- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of the remaining entries in the iterator.
- `fn into_slice(self: Self) -> &'a  mut Slice<K, V>` - Returns a mutable slice of the remaining entries in the iterator.

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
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
- **Default**
  - `fn default() -> Self`



## bevy_ecs::entity::index_map::Keys

*Struct*

An iterator over the keys of an [`EntityEquivalentIndexMap`].

This `struct` is created by the [`EntityEquivalentIndexMap::keys`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_keys_unchecked<S>(keys: map::Keys<'a, K, V>) -> Keys<'a, K, V, S>` - Constructs a [`Keys<'a, V, S>`] from a [`map::Keys<'a, V>`] unsafely.
- `fn into_inner(self: Self) -> map::Keys<'a, K, V>` - Returns the inner [`Keys`](map::Keys).

**Traits:** EntitySetIterator, FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, index: usize) -> &K`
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



## bevy_ecs::entity::index_map::Slice

*Struct*

A dynamically-sized slice of key-value pairs in an [`EntityEquivalentIndexMap`].

Equivalent to an [`indexmap::map::Slice<K, V>`] whose source [`IndexMap`]
uses [`EntityHash`].

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn new<'a>() -> &'a Self` - Returns an empty slice.
- `fn new_mut<'a>() -> &'a  mut Self` - Returns an empty mutable slice.
- `fn from_slice_unchecked(slice: &map::Slice<K, V>) -> &Self` - Constructs a [`entity::index_map::Slice`] from a [`indexmap::map::Slice`] unsafely.
- `fn from_slice_unchecked_mut(slice: & mut map::Slice<K, V>) -> & mut Self` - Constructs a [`entity::index_map::Slice`] from a [`indexmap::map::Slice`] unsafely.
- `fn as_inner(self: &Self) -> &map::Slice<K, V>` - Casts `self` to the inner slice.
- `fn from_boxed_slice_unchecked(slice: Box<map::Slice<K, V>>) -> Box<Self>` - Constructs a boxed [`entity::index_map::Slice`] from a boxed [`indexmap::map::Slice`] unsafely.
- `fn as_boxed_inner(self: &Box<Self>) -> &Box<map::Slice<K, V>>` - Casts a reference to `self` to the inner slice.
- `fn into_boxed_inner(self: Box<Self>) -> Box<map::Slice<K, V>>` - Casts `self` to the inner slice.
- `fn get_index_mut(self: & mut Self, index: usize) -> Option<(&K, & mut V)>` - Get a key-value pair by index, with mutable access to the value.
- `fn get_range<R>(self: &Self, range: R) -> Option<&Self>` - Returns a slice of key-value pairs in the given range of indices.
- `fn get_range_mut<R>(self: & mut Self, range: R) -> Option<& mut Self>` - Returns a mutable slice of key-value pairs in the given range of indices.
- `fn first_mut(self: & mut Self) -> Option<(&K, & mut V)>` - Get the first key-value pair, with mutable access to the value.
- `fn last_mut(self: & mut Self) -> Option<(&K, & mut V)>` - Get the last key-value pair, with mutable access to the value.
- `fn split_at(self: &Self, index: usize) -> (&Self, &Self)` - Divides one slice into two at an index.
- `fn split_at_mut(self: & mut Self, index: usize) -> (& mut Self, & mut Self)` - Divides one mutable slice into two at an index.
- `fn split_first(self: &Self) -> Option<((&K, &V), &Self)>` - Returns the first key-value pair and the rest of the slice,
- `fn split_first_mut(self: & mut Self) -> Option<((&K, & mut V), & mut Self)>` - Returns the first key-value pair and the rest of the slice,
- `fn split_last(self: &Self) -> Option<((&K, &V), &Self)>` - Returns the last key-value pair and the rest of the slice,
- `fn split_last_mut(self: & mut Self) -> Option<((&K, & mut V), & mut Self)>` - Returns the last key-value pair and the rest of the slice,
- `fn iter(self: &Self) -> Iter<K, V>` - Return an iterator over the key-value pairs of the map slice.
- `fn iter_mut(self: & mut Self) -> IterMut<K, V>` - Return an iterator over the key-value pairs of the map slice.
- `fn keys(self: &Self) -> Keys<K, V>` - Return an iterator over the keys of the map slice.
- `fn into_keys(self: Box<Self>) -> IntoKeys<K, V>` - Return an owning iterator over the keys of the map slice.
- `fn values_mut(self: & mut Self) -> ValuesMut<K, V>` - Return an iterator over mutable references to the values of the map slice.
- `fn into_values(self: Box<Self>) -> IntoValues<K, V>` - Return an owning iterator over the values of the map slice.

**Traits:** Eq

**Trait Implementations:**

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
  - `fn index(self: &Self, key: usize) -> &V`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFrom<usize>) -> & mut Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeTo<usize>) -> & mut Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: (Bound<usize>, Bound<usize>)) -> & mut Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFull) -> & mut Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeToInclusive<usize>) -> & mut Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: Range<usize>) -> & mut Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeInclusive<usize>) -> & mut Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: usize) -> & mut V`



