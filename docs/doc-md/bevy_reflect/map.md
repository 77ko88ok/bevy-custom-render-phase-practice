**bevy_reflect > map**

# Module: map

## Contents

**Structs**

- [`DynamicMap`](#dynamicmap) - An unordered mapping between reflected values.
- [`MapInfo`](#mapinfo) - A container for compile-time map info.

**Functions**

- [`map_apply`](#map_apply) - Applies the elements of reflected map `b` to the corresponding elements of map `a`.
- [`map_debug`](#map_debug) - The default debug formatter for [`Map`] types.
- [`map_partial_cmp`](#map_partial_cmp) - Lexicographically compares two [`Map`] values according to their iteration order
- [`map_partial_eq`](#map_partial_eq) - Compares a [`Map`] with a [`PartialReflect`] value.
- [`map_try_apply`](#map_try_apply) - Tries to apply the elements of reflected map `b` to the corresponding elements of map `a`

**Traits**

- [`Map`](#map) - A trait used to power [map-like] operations via [reflection].

---

## bevy_reflect::map::DynamicMap

*Struct*

An unordered mapping between reflected values.

**Methods:**

- `fn set_represented_type(self: & mut Self, represented_type: Option<&'static TypeInfo>)` - Sets the [type] to be represented by this `DynamicMap`.
- `fn insert<K, V>(self: & mut Self, key: K, value: V)` - Inserts a typed key-value pair into the map.

**Trait Implementations:**

- **Map**
  - `fn get(self: &Self, key: &dyn PartialReflect) -> Option<&dyn PartialReflect>`
  - `fn get_mut(self: & mut Self, key: &dyn PartialReflect) -> Option<& mut dyn PartialReflect>`
  - `fn len(self: &Self) -> usize`
  - `fn iter(self: &Self) -> Box<dyn Iterator>`
  - `fn drain(self: & mut Self) -> Vec<(Box<dyn PartialReflect>, Box<dyn PartialReflect>)>`
  - `fn retain(self: & mut Self, f: & mut dyn FnMut)`
  - `fn insert_boxed(self: & mut Self, key: Box<dyn PartialReflect>, value: Box<dyn PartialReflect>) -> Option<Box<dyn PartialReflect>>`
  - `fn remove(self: & mut Self, key: &dyn PartialReflect) -> Option<Box<dyn PartialReflect>>`
- **FromIterator**
  - `fn from_iter<I>(items: I) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> Option<&'static TypeInfo>`
  - `fn into_partial_reflect(self: Box<Self>) -> Box<dyn PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn PartialReflect`
  - `fn try_into_reflect(self: Box<Self>) -> Result<Box<dyn Reflect>, Box<dyn PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> Option<&dyn Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> Option<& mut dyn Reflect>`
  - `fn apply(self: & mut Self, value: &dyn PartialReflect)`
  - `fn try_apply(self: & mut Self, value: &dyn PartialReflect) -> Result<(), ApplyError>`
  - `fn reflect_kind(self: &Self) -> ReflectKind`
  - `fn reflect_ref(self: &Self) -> ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> ReflectMut`
  - `fn reflect_owned(self: Box<Self>) -> ReflectOwned`
  - `fn reflect_partial_eq(self: &Self, value: &dyn PartialReflect) -> Option<bool>`
  - `fn debug(self: &Self, f: & mut Formatter) -> core::fmt::Result`
  - `fn is_dynamic(self: &Self) -> bool`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromIterator**
  - `fn from_iter<I>(items: I) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_reflect::map::Map

*Trait*

A trait used to power [map-like] operations via [reflection].

Maps contain zero or more entries of a key and its associated value,
and correspond to types like [`HashMap`] and [`BTreeMap`].
The order of these entries is not guaranteed by this trait.

# Hashing and equality

All keys are expected to return a valid hash value from [`PartialReflect::reflect_hash`] and be
comparable using [`PartialReflect::reflect_partial_eq`].
If using the [`#[derive(Reflect)]`](derive@crate::Reflect) macro, this can be done by adding
`#[reflect(Hash, PartialEq)]` to the entire struct or enum.
The ordering is expected to be total, that is as if the reflected type implements the [`Eq`] trait.
This is true even for manual implementors who do not hash or compare values,
as it is still relied on by [`DynamicMap`].

# Example

```
use bevy_reflect::{PartialReflect, Reflect, map::Map};
use std::collections::HashMap;


let foo: &mut dyn Map = &mut HashMap::<u32, bool>::new();
foo.insert_boxed(Box::new(123_u32), Box::new(true));
assert_eq!(foo.len(), 1);

let field: &dyn PartialReflect = foo.get(&123_u32).unwrap();
assert_eq!(field.try_downcast_ref::<bool>(), Some(&true));
```

[`HashMap`]: std::collections::HashMap
[`BTreeMap`]: alloc::collections::BTreeMap
[map-like]: https://doc.rust-lang.org/book/ch08-03-hash-maps.html
[reflection]: crate

**Methods:**

- `get`: Returns a reference to the value associated with the given key.
- `get_mut`: Returns a mutable reference to the value associated with the given key.
- `len`: Returns the number of elements in the map.
- `is_empty`: Returns `true` if the list contains no elements.
- `iter`: Returns an iterator over the key-value pairs of the map.
- `drain`: Drain the key-value pairs of this map to get a vector of owned values.
- `retain`: Retain only the elements specified by the predicate.
- `to_dynamic_map`: Creates a new [`DynamicMap`] from this map.
- `insert_boxed`: Inserts a key-value pair into the map.
- `remove`: Removes an entry from the map.
- `get_represented_map_info`: Will return `None` if [`TypeInfo`] is not available.



## bevy_reflect::map::MapInfo

*Struct*

A container for compile-time map info.

**Methods:**

- `fn new<TMap, TKey, TValue>() -> Self` - Create a new [`MapInfo`].
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn key_info(self: &Self) -> Option<&'static TypeInfo>` - The [`TypeInfo`] of the key type.
- `fn key_ty(self: &Self) -> Type` - The [type] of the key type.
- `fn value_info(self: &Self) -> Option<&'static TypeInfo>` - The [`TypeInfo`] of the value type.
- `fn value_ty(self: &Self) -> Type` - The [type] of the value type.
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.
- `fn with_generics(self: Self, generics: crate::generics::Generics) -> Self` - Sets the generic parameters for this type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::map::map_apply

*Function*

Applies the elements of reflected map `b` to the corresponding elements of map `a`.

If a key from `b` does not exist in `a`, the value is cloned and inserted.
If a key from `a` does not exist in `b`, the value is removed.

# Panics

This function panics if `b` is not a reflected map.

```rust
fn map_apply<M>(a: & mut M, b: &dyn PartialReflect)
```



## bevy_reflect::map::map_debug

*Function*

The default debug formatter for [`Map`] types.

# Example
```
# use std::collections::HashMap;
use bevy_reflect::Reflect;

let mut my_map = HashMap::new();
my_map.insert(123, String::from("Hello"));
println!("{:#?}", &my_map as &dyn Reflect);

// Output:

// {
//   123: "Hello",
// }
```

```rust
fn map_debug(dyn_map: &dyn Map, f: & mut core::fmt::Formatter) -> core::fmt::Result
```



## bevy_reflect::map::map_partial_cmp

*Function*

Lexicographically compares two [`Map`] values according to their iteration order
(suitable for ordered maps like `BTreeMap`).

For each entry pair `(a_k, a_v)` and `(b_k, b_v)` in the iteration order,
compare `a_k` to `b_k` using `reflect_partial_cmp`, returning the first
non-equal ordering. If keys are equal, compare values `a_v` and `b_v `similarly. If all
compared entries are equal, the shorter map is `Less` and longer is `Greater`.

Returns [`None`] if the comparison couldn't be performed (kinds mismatch or
an element comparison returns `None`).

```rust
fn map_partial_cmp<M>(a: &M, b: &dyn PartialReflect) -> Option<::core::cmp::Ordering>
```



## bevy_reflect::map::map_partial_eq

*Function*

Compares a [`Map`] with a [`PartialReflect`] value.

Returns true if and only if all of the following are true:
- `b` is a map;
- `b` is the same length as `a`;
- For each key-value pair in `a`, `b` contains a value for the given key,
  and [`PartialReflect::reflect_partial_eq`] returns `Some(true)` for the two values.

Returns [`None`] if the comparison couldn't even be performed.

```rust
fn map_partial_eq<M>(a: &M, b: &dyn PartialReflect) -> Option<bool>
```



## bevy_reflect::map::map_try_apply

*Function*

Tries to apply the elements of reflected map `b` to the corresponding elements of map `a`
and returns a Result.

If a key from `b` does not exist in `a`, the value is cloned and inserted.
If a key from `a` does not exist in `b`, the value is removed.

# Errors

This function returns an [`ApplyError::MismatchedKinds`] if `b` is not a reflected map or if
applying elements to each other fails.

```rust
fn map_try_apply<M>(a: & mut M, b: &dyn PartialReflect) -> Result<(), crate::ApplyError>
```



