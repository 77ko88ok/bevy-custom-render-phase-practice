**bevy_reflect > tuple**

# Module: tuple

## Contents

**Structs**

- [`DynamicTuple`](#dynamictuple) - A tuple which allows fields to be added at runtime.
- [`TupleFieldIter`](#tuplefielditer) - An iterator over the field values of a tuple.
- [`TupleInfo`](#tupleinfo) - A container for compile-time tuple info.

**Functions**

- [`tuple_apply`](#tuple_apply) - Applies the elements of `b` to the corresponding elements of `a`.
- [`tuple_debug`](#tuple_debug) - The default debug formatter for [`Tuple`] types.
- [`tuple_partial_cmp`](#tuple_partial_cmp) - Lexicographically compares two [`Tuple`] values and returns their ordering.
- [`tuple_partial_eq`](#tuple_partial_eq) - Compares a [`Tuple`] with a [`PartialReflect`] value.
- [`tuple_try_apply`](#tuple_try_apply) - Tries to apply the elements of `b` to the corresponding elements of `a` and

**Traits**

- [`GetTupleField`](#gettuplefield) - A convenience trait which combines fetching and downcasting of tuple
- [`Tuple`](#tuple) - A trait used to power [tuple-like] operations via [reflection].

---

## bevy_reflect::tuple::DynamicTuple

*Struct*

A tuple which allows fields to be added at runtime.

**Methods:**

- `fn set_represented_type(self: & mut Self, represented_type: Option<&'static TypeInfo>)` - Sets the [type] to be represented by this `DynamicTuple`.
- `fn insert_boxed(self: & mut Self, value: Box<dyn PartialReflect>)` - Appends an element with value `value` to the tuple.
- `fn insert<T>(self: & mut Self, value: T)` - Appends a typed element with value `value` to the tuple.

**Trait Implementations:**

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
  - `fn reflect_kind(self: &Self) -> ReflectKind`
  - `fn reflect_ref(self: &Self) -> ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> ReflectMut`
  - `fn reflect_owned(self: Box<Self>) -> ReflectOwned`
  - `fn try_apply(self: & mut Self, value: &dyn PartialReflect) -> Result<(), ApplyError>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn PartialReflect) -> Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn PartialReflect) -> Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut Formatter) -> core::fmt::Result`
  - `fn is_dynamic(self: &Self) -> bool`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Default**
  - `fn default() -> Self`
- **FromIterator**
  - `fn from_iter<I>(fields: I) -> Self`
- **Tuple**
  - `fn field(self: &Self, index: usize) -> Option<&dyn PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> Option<& mut dyn PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> TupleFieldIter`
  - `fn drain(self: Box<Self>) -> Vec<Box<dyn PartialReflect>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_reflect::tuple::GetTupleField

*Trait*

A convenience trait which combines fetching and downcasting of tuple
fields.

# Example

```
use bevy_reflect::tuple::GetTupleField;

# fn main() {
let foo = ("blue".to_string(), 42_i32);

assert_eq!(foo.get_field::<String>(0), Some(&"blue".to_string()));
assert_eq!(foo.get_field::<i32>(1), Some(&42));
# }
```

**Methods:**

- `get_field`: Returns a reference to the value of the field with index `index`,
- `get_field_mut`: Returns a mutable reference to the value of the field with index



## bevy_reflect::tuple::Tuple

*Trait*

A trait used to power [tuple-like] operations via [reflection].

This trait uses the [`Reflect`] trait to allow implementors to have their fields
be dynamically addressed by index.

This trait is automatically implemented for arbitrary tuples of up to 12
elements, provided that each element implements [`Reflect`].

# Example

```
use bevy_reflect::{PartialReflect, tuple::Tuple};

let foo = (123_u32, true);
assert_eq!(foo.field_len(), 2);

let field: &dyn PartialReflect = foo.field(0).unwrap();
assert_eq!(field.try_downcast_ref::<u32>(), Some(&123));
```

[tuple-like]: https://doc.rust-lang.org/book/ch03-02-data-types.html#the-tuple-type
[reflection]: crate

**Methods:**

- `field`: Returns a reference to the value of the field with index `index` as a
- `field_mut`: Returns a mutable reference to the value of the field with index `index`
- `field_len`: Returns the number of fields in the tuple.
- `iter_fields`: Returns an iterator over the values of the tuple's fields.
- `drain`: Drain the fields of this tuple to get a vector of owned values.
- `to_dynamic_tuple`: Creates a new [`DynamicTuple`] from this tuple.
- `get_represented_tuple_info`: Will return `None` if [`TypeInfo`] is not available.



## bevy_reflect::tuple::TupleFieldIter

*Struct*

An iterator over the field values of a tuple.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(value: &'a dyn Tuple) -> Self` - Creates a new [`TupleFieldIter`].

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## bevy_reflect::tuple::TupleInfo

*Struct*

A container for compile-time tuple info.

**Methods:**

- `fn new<T>(fields: &[UnnamedField]) -> Self` - Create a new [`TupleInfo`].
- `fn field_at(self: &Self, index: usize) -> Option<&UnnamedField>` - Get the field at the given index.
- `fn iter(self: &Self) -> Iter<UnnamedField>` - Iterate over the fields of this tuple.
- `fn field_len(self: &Self) -> usize` - The total number of fields in this tuple.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.
- `fn with_generics(self: Self, generics: crate::generics::Generics) -> Self` - Sets the generic parameters for this type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::tuple::tuple_apply

*Function*

Applies the elements of `b` to the corresponding elements of `a`.

# Panics

This function panics if `b` is not a tuple.

```rust
fn tuple_apply<T>(a: & mut T, b: &dyn PartialReflect)
```



## bevy_reflect::tuple::tuple_debug

*Function*

The default debug formatter for [`Tuple`] types.

# Example
```
use bevy_reflect::Reflect;

let my_tuple: &dyn Reflect = &(1, 2, 3);
println!("{:#?}", my_tuple);

// Output:

// (
//   1,
//   2,
//   3,
// )
```

```rust
fn tuple_debug(dyn_tuple: &dyn Tuple, f: & mut core::Formatter) -> core::fmt::Result
```



## bevy_reflect::tuple::tuple_partial_cmp

*Function*

Lexicographically compares two [`Tuple`] values and returns their ordering.

Returns [`None`] if the comparison couldn't be performed (e.g., kinds mismatch
or an element comparison returns `None`).

```rust
fn tuple_partial_cmp<T>(a: &T, b: &dyn PartialReflect) -> Option<::core::cmp::Ordering>
```



## bevy_reflect::tuple::tuple_partial_eq

*Function*

Compares a [`Tuple`] with a [`PartialReflect`] value.

Returns true if and only if all of the following are true:
- `b` is a tuple;
- `b` has the same number of elements as `a`;
- [`PartialReflect::reflect_partial_eq`] returns `Some(true)` for pairwise elements of `a` and `b`.

Returns [`None`] if the comparison couldn't even be performed.

```rust
fn tuple_partial_eq<T>(a: &T, b: &dyn PartialReflect) -> Option<bool>
```



## bevy_reflect::tuple::tuple_try_apply

*Function*

Tries to apply the elements of `b` to the corresponding elements of `a` and
returns a Result.

# Errors

This function returns an [`ApplyError::MismatchedKinds`] if `b` is not a tuple or if
applying elements to each other fails.

```rust
fn tuple_try_apply<T>(a: & mut T, b: &dyn PartialReflect) -> Result<(), crate::ApplyError>
```



