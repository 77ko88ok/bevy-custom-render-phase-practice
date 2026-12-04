**bevy_ecs > entity > hash_set**

# Module: entity::hash_set

## Contents

**Structs**

- [`Drain`](#drain) - A draining iterator over the items of an [`EntityEquivalentHashSet`].
- [`EntityEquivalentHashSet`](#entityequivalenthashset) - A [`HashSet`] pre-configured to use [`EntityHash`] hashing.
- [`ExtractIf`](#extractif) - A draining iterator over entries of a [`EntityEquivalentHashSet`] which don't satisfy the predicate `f`.
- [`IntoIter`](#intoiter) - Owning iterator over the items of an [`EntityEquivalentHashSet`].
- [`Iter`](#iter) - An iterator over the items of an [`EntityEquivalentHashSet`].

**Type Aliases**

- [`EntityHashSet`](#entityhashset) - An [`HashSet`] pre-configured to use [`EntityHash`] hashing with an [`Entity`].

---

## bevy_ecs::entity::hash_set::Drain

*Struct*

A draining iterator over the items of an [`EntityEquivalentHashSet`].

This struct is created by the [`drain`] method on [`EntityEquivalentHashSet`]. See its documentation for more.

[`drain`]: EntityEquivalentHashSet::drain

**Generic Parameters:**
- 'a
- K
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_drain_unchecked<S>(drain: hash_set::Drain<'a, K>) -> Drain<'a, K, S>` - Constructs a [`Drain<'a, K, S>`] from a [`hash_set::Drain<'a, K>`] unsafely.
- `fn into_inner(self: Self) -> hash_set::Drain<'a, K>` - Returns the inner [`Drain`](hash_set::Drain).

**Traits:** EntitySetIterator, FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::entity::hash_set::EntityEquivalentHashSet

*Struct*

A [`HashSet`] pre-configured to use [`EntityHash`] hashing.

**Generic Parameters:**
- K

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates an empty `EntityEquivalentHashSet`.
- `fn with_capacity(n: usize) -> Self` - Creates an empty `EntityEquivalentHashSet` with the specified capacity.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the set contains no elements.
- `fn from_hash_set(set: HashSet<K, EntityHash>) -> Self` - Constructs an `EntityHashSet` from an [`HashSet`].
- `fn into_inner(self: Self) -> HashSet<K, EntityHash>` - Returns the inner [`HashSet`].
- `fn drain(self: & mut Self) -> Drain<K>` - Clears the set, returning all elements in an iterator.
- `fn iter(self: &Self) -> Iter<K>` - An iterator visiting all elements in arbitrary order.
- `fn extract_if<F>(self: & mut Self, f: F) -> ExtractIf<K, F>` - Drains elements which are true under the given predicate,

**Traits:** Eq

**Trait Implementations:**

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
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &Self)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **From**
  - `fn from(value: [K; N]) -> Self`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &Self)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &Self)`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **FromIterator**
  - `fn from_iter<I>(iterable: I) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **FromEntitySetIterator**
  - `fn from_entity_set_iter<I>(set_iter: I) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &Self)`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **From**
  - `fn from(value: HashSet<K, EntityHash>) -> Self`



## bevy_ecs::entity::hash_set::EntityHashSet

*Type Alias*: `EntityEquivalentHashSet<super::Entity>`

An [`HashSet`] pre-configured to use [`EntityHash`] hashing with an [`Entity`].



## bevy_ecs::entity::hash_set::ExtractIf

*Struct*

A draining iterator over entries of a [`EntityEquivalentHashSet`] which don't satisfy the predicate `f`.

This struct is created by the [`extract_if`] method on [`EntityEquivalentHashSet`]. See its documentation for more.

[`extract_if`]: EntityEquivalentHashSet::extract_if

**Generic Parameters:**
- 'a
- K
- F
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_extract_if_unchecked<S>(extract_if: hash_set::ExtractIf<'a, K, F>) -> ExtractIf<'a, K, F, S>` - Constructs a [`ExtractIf<'a, K, F, S>`] from a [`hash_set::ExtractIf<'a, K, F>`] unsafely.
- `fn into_inner(self: Self) -> hash_set::ExtractIf<'a, K, F>` - Returns the inner [`ExtractIf`](hash_set::ExtractIf).

**Traits:** FusedIterator, EntitySetIterator

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ecs::entity::hash_set::IntoIter

*Struct*

Owning iterator over the items of an [`EntityEquivalentHashSet`].

This struct is created by the [`into_iter`] method on [`EntityEquivalentHashSet`] (provided by the [`IntoIterator`] trait). See its documentation for more.

[`into_iter`]: EntityEquivalentHashSet::into_iter

**Generic Parameters:**
- K
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_into_iter_unchecked<S>(into_iter: hash_set::IntoIter<K>) -> IntoIter<K, S>` - Constructs a [`IntoIter<K, S>`] from a [`hash_set::IntoIter<K>`] unsafely.
- `fn into_inner(self: Self) -> hash_set::IntoIter<K>` - Returns the inner [`IntoIter`](hash_set::IntoIter).

**Traits:** FusedIterator, EntitySetIterator, ExactSizeIterator

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::entity::hash_set::Iter

*Struct*

An iterator over the items of an [`EntityEquivalentHashSet`].

This struct is created by the [`iter`] method on [`EntityEquivalentHashSet`]. See its documentation for more.

[`iter`]: EntityEquivalentHashSet::iter

**Generic Parameters:**
- 'a
- K
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_iter_unchecked<S>(iter: hash_set::Iter<'a, K>) -> Iter<'a, K, S>` - Constructs a [`Iter<'a, K, S>`] from a [`hash_set::Iter<'a, K>`] unsafely.
- `fn into_inner(self: Self) -> hash_set::Iter<'a, K>` - Returns the inner [`Iter`](hash_set::Iter).

**Traits:** FusedIterator, EntitySetIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



