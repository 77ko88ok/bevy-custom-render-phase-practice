**bevy_reflect > set**

# Module: set

## Contents

**Structs**

- [`DynamicSet`](#dynamicset) - An unordered set of reflected values.
- [`SetInfo`](#setinfo) - A container for compile-time set info.

**Functions**

- [`set_apply`](#set_apply) - Applies the elements of reflected set `b` to the corresponding elements of set `a`.
- [`set_debug`](#set_debug) - The default debug formatter for [`Set`] types.
- [`set_partial_eq`](#set_partial_eq) - Compares a [`Set`] with a [`PartialReflect`] value.
- [`set_try_apply`](#set_try_apply) - Tries to apply the elements of reflected set `b` to the corresponding elements of set `a`

**Traits**

- [`Set`](#set) - A trait used to power [set-like] operations via [reflection].

---

## bevy_reflect::set::DynamicSet

*Struct*

An unordered set of reflected values.

**Methods:**

- `fn set_represented_type(self: & mut Self, represented_type: Option<&'static TypeInfo>)` - Sets the [type] to be represented by this `DynamicSet`.
- `fn insert<V>(self: & mut Self, value: V)` - Inserts a typed value into the set.

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<I>(values: I) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Set**
  - `fn get(self: &Self, value: &dyn PartialReflect) -> Option<&dyn PartialReflect>`
  - `fn len(self: &Self) -> usize`
  - `fn iter(self: &Self) -> Box<dyn Iterator>`
  - `fn drain(self: & mut Self) -> Vec<Box<dyn PartialReflect>>`
  - `fn retain(self: & mut Self, f: & mut dyn FnMut)`
  - `fn insert_boxed(self: & mut Self, value: Box<dyn PartialReflect>) -> bool`
  - `fn remove(self: & mut Self, value: &dyn PartialReflect) -> bool`
  - `fn contains(self: &Self, value: &dyn PartialReflect) -> bool`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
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
- **FromIterator**
  - `fn from_iter<I>(values: I) -> Self`



## bevy_reflect::set::Set

*Trait*

A trait used to power [set-like] operations via [reflection].

Sets contain zero or more entries of a fixed type, and correspond to types
like [`HashSet`] and [`BTreeSet`].
The order of these entries is not guaranteed by this trait.

# Hashing and equality

All values are expected to return a valid hash value from [`PartialReflect::reflect_hash`] and be
comparable using [`PartialReflect::reflect_partial_eq`].
If using the [`#[derive(Reflect)]`](derive@crate::Reflect) macro, this can be done by adding
`#[reflect(Hash, PartialEq)]` to the entire struct or enum.
The ordering is expected to be total, that is as if the reflected type implements the [`Eq`] trait.
This is true even for manual implementors who do not hash or compare values,
as it is still relied on by [`DynamicSet`].

# Example

```
use bevy_reflect::{PartialReflect, set::Set};
use std::collections::HashSet;


let foo: &mut dyn Set = &mut HashSet::<u32>::new();
foo.insert_boxed(Box::new(123_u32));
assert_eq!(foo.len(), 1);

let field: &dyn PartialReflect = foo.get(&123_u32).unwrap();
assert_eq!(field.try_downcast_ref::<u32>(), Some(&123_u32));
```

[`HashSet`]: std::collections::HashSet
[`BTreeSet`]: alloc::collections::BTreeSet
[set-like]: https://doc.rust-lang.org/stable/std/collections/struct.HashSet.html
[reflection]: crate

**Methods:**

- `get`: Returns a reference to the value.
- `len`: Returns the number of elements in the set.
- `is_empty`: Returns `true` if the list contains no elements.
- `iter`: Returns an iterator over the values of the set.
- `drain`: Drain the values of this set to get a vector of owned values.
- `retain`: Retain only the elements specified by the predicate.
- `to_dynamic_set`: Creates a new [`DynamicSet`] from this set.
- `insert_boxed`: Inserts a value into the set.
- `remove`: Removes a value from the set.
- `contains`: Checks if the given value is contained in the set



## bevy_reflect::set::SetInfo

*Struct*

A container for compile-time set info.

**Methods:**

- `fn new<TSet, TValue>() -> Self` - Create a new [`SetInfo`].
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn value_ty(self: &Self) -> Type` - The [type] of the value.
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.
- `fn with_generics(self: Self, generics: crate::generics::Generics) -> Self` - Sets the generic parameters for this type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::set::set_apply

*Function*

Applies the elements of reflected set `b` to the corresponding elements of set `a`.

If a value from `b` does not exist in `a`, the value is cloned and inserted.
If a value from `a` does not exist in `b`, the value is removed.

# Panics

This function panics if `b` is not a reflected set.

```rust
fn set_apply<M>(a: & mut M, b: &dyn PartialReflect)
```



## bevy_reflect::set::set_debug

*Function*

The default debug formatter for [`Set`] types.

# Example
```
# use std::collections::HashSet;
use bevy_reflect::Reflect;

let mut my_set = HashSet::new();
my_set.insert(String::from("Hello"));
println!("{:#?}", &my_set as &dyn Reflect);

// Output:

// {
//   "Hello",
// }
```

```rust
fn set_debug(dyn_set: &dyn Set, f: & mut core::fmt::Formatter) -> core::fmt::Result
```



## bevy_reflect::set::set_partial_eq

*Function*

Compares a [`Set`] with a [`PartialReflect`] value.

Returns true if and only if all of the following are true:
- `b` is a set;
- `b` is the same length as `a`;
- For each value pair in `a`, `b` contains the value too,
  and [`PartialReflect::reflect_partial_eq`] returns `Some(true)` for the two values.

Returns [`None`] if the comparison couldn't even be performed.

```rust
fn set_partial_eq<M>(a: &M, b: &dyn PartialReflect) -> Option<bool>
```



## bevy_reflect::set::set_try_apply

*Function*

Tries to apply the elements of reflected set `b` to the corresponding elements of set `a`
and returns a Result.

If a value from `b` does not exist in `a`, the value is cloned and inserted.
If a value from `a` does not exist in `b`, the value is removed.

# Errors

This function returns an [`ApplyError::MismatchedKinds`] if `b` is not a reflected set or if
applying elements to each other fails.

```rust
fn set_try_apply<S>(a: & mut S, b: &dyn PartialReflect) -> Result<(), crate::ApplyError>
```



