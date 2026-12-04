**bevy_reflect > tuple_struct**

# Module: tuple_struct

## Contents

**Structs**

- [`DynamicTupleStruct`](#dynamictuplestruct) - A tuple struct which allows fields to be added at runtime.
- [`TupleStructFieldIter`](#tuplestructfielditer) - An iterator over the field values of a tuple struct.
- [`TupleStructInfo`](#tuplestructinfo) - A container for compile-time tuple struct info.

**Functions**

- [`tuple_struct_debug`](#tuple_struct_debug) - The default debug formatter for [`TupleStruct`] types.
- [`tuple_struct_partial_cmp`](#tuple_struct_partial_cmp) - Lexicographically compares two [`TupleStruct`] values and returns their ordering.
- [`tuple_struct_partial_eq`](#tuple_struct_partial_eq) - Compares a [`TupleStruct`] with a [`PartialReflect`] value.

**Traits**

- [`GetTupleStructField`](#gettuplestructfield) - A convenience trait which combines fetching and downcasting of tuple
- [`TupleStruct`](#tuplestruct) - A trait used to power [tuple struct-like] operations via [reflection].

---

## bevy_reflect::tuple_struct::DynamicTupleStruct

*Struct*

A tuple struct which allows fields to be added at runtime.

**Methods:**

- `fn set_represented_type(self: & mut Self, represented_type: Option<&'static TypeInfo>)` - Sets the [type] to be represented by this `DynamicTupleStruct`.
- `fn insert_boxed(self: & mut Self, value: Box<dyn PartialReflect>)` - Appends an element with value `value` to the tuple struct.
- `fn insert<T>(self: & mut Self, value: T)` - Appends a typed element with value `value` to the tuple struct.

**Trait Implementations:**

- **From**
  - `fn from(value: DynamicTuple) -> Self`
- **Default**
  - `fn default() -> Self`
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
  - `fn try_apply(self: & mut Self, value: &dyn PartialReflect) -> Result<(), ApplyError>`
  - `fn reflect_kind(self: &Self) -> ReflectKind`
  - `fn reflect_ref(self: &Self) -> ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> ReflectMut`
  - `fn reflect_owned(self: Box<Self>) -> ReflectOwned`
  - `fn reflect_partial_eq(self: &Self, value: &dyn PartialReflect) -> Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn PartialReflect) -> Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut Formatter) -> core::fmt::Result`
  - `fn is_dynamic(self: &Self) -> bool`
- **FromIterator**
  - `fn from_iter<I>(fields: I) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> Option<&dyn PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> Option<& mut dyn PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> TupleStructFieldIter`



## bevy_reflect::tuple_struct::GetTupleStructField

*Trait*

A convenience trait which combines fetching and downcasting of tuple
struct fields.

# Example

```
use bevy_reflect::{tuple_struct::GetTupleStructField, Reflect};

#[derive(Reflect)]
struct Foo(String);

# fn main() {
let mut foo = Foo("Hello, world!".to_string());

foo.get_field_mut::<String>(0).unwrap().truncate(5);
assert_eq!(foo.get_field::<String>(0), Some(&"Hello".to_string()));
# }
```

**Methods:**

- `get_field`: Returns a reference to the value of the field with index `index`,
- `get_field_mut`: Returns a mutable reference to the value of the field with index



## bevy_reflect::tuple_struct::TupleStruct

*Trait*

A trait used to power [tuple struct-like] operations via [reflection].

This trait uses the [`Reflect`] trait to allow implementors to have their fields
be dynamically addressed by index.

When using [`#[derive(Reflect)]`](derive@crate::Reflect) on a tuple struct,
this trait will be automatically implemented.

# Example

```
use bevy_reflect::{PartialReflect, Reflect, tuple_struct::TupleStruct};

#[derive(Reflect)]
struct Foo(u32);

let foo = Foo(123);

assert_eq!(foo.field_len(), 1);

let field: &dyn PartialReflect = foo.field(0).unwrap();
assert_eq!(field.try_downcast_ref::<u32>(), Some(&123));
```

[tuple struct-like]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html#using-tuple-structs-without-named-fields-to-create-different-types
[reflection]: crate

**Methods:**

- `field`: Returns a reference to the value of the field with index `index` as a
- `field_mut`: Returns a mutable reference to the value of the field with index `index`
- `field_len`: Returns the number of fields in the tuple struct.
- `iter_fields`: Returns an iterator over the values of the tuple struct's fields.
- `to_dynamic_tuple_struct`: Creates a new [`DynamicTupleStruct`] from this tuple struct.
- `get_represented_tuple_struct_info`: Will return `None` if [`TypeInfo`] is not available.



## bevy_reflect::tuple_struct::TupleStructFieldIter

*Struct*

An iterator over the field values of a tuple struct.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(value: &'a dyn TupleStruct) -> Self` - Creates a new [`TupleStructFieldIter`].

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## bevy_reflect::tuple_struct::TupleStructInfo

*Struct*

A container for compile-time tuple struct info.

**Methods:**

- `fn new<T>(fields: &[UnnamedField]) -> Self` - Create a new [`TupleStructInfo`].
- `fn with_custom_attributes(self: Self, custom_attributes: CustomAttributes) -> Self` - Sets the custom attributes for this struct.
- `fn field_at(self: &Self, index: usize) -> Option<&UnnamedField>` - Get the field at the given index.
- `fn iter(self: &Self) -> Iter<UnnamedField>` - Iterate over the fields of this struct.
- `fn field_len(self: &Self) -> usize` - The total number of fields in this struct.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn custom_attributes(self: &Self) -> &$crate::attributes::CustomAttributes` - Returns the custom attributes for this item.
- `fn get_attribute<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>` - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- `fn has_attribute<T>(self: &Self) -> bool` - Returns `true` if this item has a custom attribute of the specified type.
- `fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool` - Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.
- `fn with_generics(self: Self, generics: crate::generics::Generics) -> Self` - Sets the generic parameters for this type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::tuple_struct::tuple_struct_debug

*Function*

The default debug formatter for [`TupleStruct`] types.

# Example
```
use bevy_reflect::Reflect;
#[derive(Reflect)]
struct MyTupleStruct(usize);

let my_tuple_struct: &dyn Reflect = &MyTupleStruct(123);
println!("{:#?}", my_tuple_struct);

// Output:

// MyTupleStruct (
//   123,
// )
```

```rust
fn tuple_struct_debug(dyn_tuple_struct: &dyn TupleStruct, f: & mut core::Formatter) -> core::fmt::Result
```



## bevy_reflect::tuple_struct::tuple_struct_partial_cmp

*Function*

Lexicographically compares two [`TupleStruct`] values and returns their ordering.

Returns [`None`] if the comparison couldn't be performed (e.g., kinds mismatch
or an element comparison returns `None`).

```rust
fn tuple_struct_partial_cmp(a: &dyn TupleStruct, b: &dyn PartialReflect) -> Option<::core::cmp::Ordering>
```



## bevy_reflect::tuple_struct::tuple_struct_partial_eq

*Function*

Compares a [`TupleStruct`] with a [`PartialReflect`] value.

Returns true if and only if all of the following are true:
- `b` is a tuple struct;
- `b` has the same number of fields as `a`;
- [`PartialReflect::reflect_partial_eq`] returns `Some(true)` for pairwise fields of `a` and `b`.

Returns [`None`] if the comparison couldn't even be performed.

```rust
fn tuple_struct_partial_eq(a: &dyn TupleStruct, b: &dyn PartialReflect) -> Option<bool>
```



