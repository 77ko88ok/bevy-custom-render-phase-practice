**bevy_ecs > entity > hash_map**

# Module: entity::hash_map

## Contents

**Structs**

- [`EntityEquivalentHashMap`](#entityequivalenthashmap) - A [`HashMap`] pre-configured to use [`EntityHash`] hashing.
- [`IntoKeys`](#intokeys) - An owning iterator over the keys of a [`EntityEquivalentHashMap`] in arbitrary order.
- [`Keys`](#keys) - An iterator over the keys of a [`EntityEquivalentHashMap`] in arbitrary order.

**Type Aliases**

- [`EntityHashMap`](#entityhashmap) - A [`HashMap`] pre-configured to use [`EntityHash`] hashing with an [`Entity`].

---

## bevy_ecs::entity::hash_map::EntityEquivalentHashMap

*Struct*

A [`HashMap`] pre-configured to use [`EntityHash`] hashing.

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates an empty `EntityEquivalentHashMap`.
- `fn with_capacity(n: usize) -> Self` - Creates an empty `EntityEquivalentHashMap` with the specified capacity.
- `fn from_index_map(set: HashMap<K, V, EntityHash>) -> Self` - Constructs an `EntityEquivalentHashMap` from an [`HashMap`].
- `fn into_inner(self: Self) -> HashMap<K, V, EntityHash>` - Returns the inner [`HashMap`].
- `fn keys(self: &Self) -> Keys<K, V>` - An iterator visiting all keys in arbitrary order.
- `fn into_keys(self: Self) -> IntoKeys<K, V>` - Creates a consuming iterator visiting all the keys in arbitrary order.

**Traits:** Eq

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: HashMap<K, V, EntityHash>) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **From**
  - `fn from(value: [(K, V); N]) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **FromIterator**
  - `fn from_iter<I>(iterable: I) -> Self`



## bevy_ecs::entity::hash_map::EntityHashMap

*Type Alias*: `EntityEquivalentHashMap<super::Entity, V>`

A [`HashMap`] pre-configured to use [`EntityHash`] hashing with an [`Entity`].



## bevy_ecs::entity::hash_map::IntoKeys

*Struct*

An owning iterator over the keys of a [`EntityEquivalentHashMap`] in arbitrary order.
The iterator element type is [`Entity`].

This struct is created by the [`into_keys`] method on [`EntityEquivalentHashMap`].
See its documentation for more.
The map cannot be used after calling that method.

[`into_keys`]: EntityEquivalentHashMap::into_keys

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_into_keys_unchecked<S>(into_keys: hash_map::IntoKeys<K, V>) -> IntoKeys<K, V, S>` - Constructs a [`IntoKeys<K, V, S>`] from a [`hash_map::IntoKeys<K, V>`] unsafely.
- `fn into_inner(self: Self) -> hash_map::IntoKeys<K, V>` - Returns the inner [`IntoKeys`](hash_map::IntoKeys).

**Traits:** ExactSizeIterator, EntitySetIterator, FusedIterator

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



## bevy_ecs::entity::hash_map::Keys

*Struct*

An iterator over the keys of a [`EntityEquivalentHashMap`] in arbitrary order.
The iterator element type is `&'a K`.

This struct is created by the [`keys`] method on [`EntityEquivalentHashMap`]. See its documentation for more.

[`keys`]: EntityEquivalentHashMap::keys

**Generic Parameters:**
- 'a
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn from_keys_unchecked<S>(keys: hash_map::Keys<'a, K, V>) -> Keys<'a, K, V, S>` - Constructs a [`Keys<'a, K, V, S>`] from a [`hash_map::Keys<'a, K, V>`] unsafely.
- `fn into_inner(self: Self) -> hash_map::Keys<'a, K, V>` - Returns the inner [`Keys`](hash_map::Keys).

**Traits:** EntitySetIterator, FusedIterator, ExactSizeIterator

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
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



