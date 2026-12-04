**bevy_reflect > structs**

# Module: structs

## Contents

**Structs**

- [`DynamicStruct`](#dynamicstruct) - A struct type which allows fields to be added at runtime.
- [`FieldIter`](#fielditer) - An iterator over the names and fields of a struct.
- [`StructInfo`](#structinfo) - A container for compile-time named struct info.

**Functions**

- [`struct_debug`](#struct_debug) - The default debug formatter for [`Struct`] types.
- [`struct_partial_cmp`](#struct_partial_cmp) - Lexicographically compares two [`Struct`] values and returns their ordering.
- [`struct_partial_eq`](#struct_partial_eq) - Compares a [`Struct`] with a [`PartialReflect`] value.

**Traits**

- [`GetField`](#getfield) - A convenience trait which combines fetching and downcasting of struct
- [`Struct`](#struct) - A trait used to power [struct-like] operations via [reflection].

---

## bevy_reflect::structs::DynamicStruct

*Struct*

A struct type which allows fields to be added at runtime.

**Methods:**

- `fn set_represented_type(self: & mut Self, represented_type: Option<&'static TypeInfo>)` - Sets the [type] to be represented by this `DynamicStruct`.
- `fn insert_boxed<'a, impl Into<Cow<'a, str>>>(self: & mut Self, name: impl Trait, field: Box<dyn PartialReflect>)` - Inserts a field named `name` with value `value` into the struct.
- `fn insert<'a, T, impl Into<Cow<'a, str>>>(self: & mut Self, name: impl Trait, field: T)` - Inserts a field named `name` with the typed value `value` into the struct.
- `fn remove_at(self: & mut Self, index: usize) -> Option<(Cow<'static, str>, Box<dyn PartialReflect>)>` - Removes a field at `index`.
- `fn remove_if<F>(self: & mut Self, f: F) -> Option<(Cow<'static, str>, Box<dyn PartialReflect>)>` - Removes the first field that satisfies the given predicate, `f`.
- `fn remove_by_name(self: & mut Self, name: &str) -> Option<(Cow<'static, str>, Box<dyn PartialReflect>)>` - Removes a field by `name`.

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<I>(fields: I) -> Self` - Create a dynamic struct that doesn't represent a type from the
- **Struct**
  - `fn field(self: &Self, name: &str) -> Option<&dyn PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> Option<& mut dyn PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> Option<&dyn PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> Option<& mut dyn PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> Option<usize>` - Gets the index of the field with the given name.
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> FieldIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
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
  - `fn try_apply(self: & mut Self, value: &dyn PartialReflect) -> Result<(), ApplyError>`
  - `fn reflect_kind(self: &Self) -> ReflectKind`
  - `fn reflect_ref(self: &Self) -> ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> ReflectMut`
  - `fn reflect_owned(self: Box<Self>) -> ReflectOwned`
  - `fn reflect_partial_eq(self: &Self, value: &dyn PartialReflect) -> Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn PartialReflect) -> Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut Formatter) -> core::fmt::Result`
  - `fn is_dynamic(self: &Self) -> bool`



## bevy_reflect::structs::FieldIter

*Struct*

An iterator over the names and fields of a struct.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(value: &'a dyn Struct) -> Self` - Creates a new [`FieldIter`].

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## bevy_reflect::structs::GetField

*Trait*

A convenience trait which combines fetching and downcasting of struct
fields.

# Example

```
use bevy_reflect::{structs::GetField, Reflect};

#[derive(Reflect)]
struct Foo {
    bar: String,
}

# fn main() {
let mut foo = Foo { bar: "Hello, world!".to_string() };

foo.get_field_mut::<String>("bar").unwrap().truncate(5);
assert_eq!(foo.get_field::<String>("bar"), Some(&"Hello".to_string()));
# }
```

**Methods:**

- `get_field`: Gets a reference to the value of the field named `name`, downcast to
- `get_field_mut`: Gets a mutable reference to the value of the field named `name`,



## bevy_reflect::structs::Struct

*Trait*

A trait used to power [struct-like] operations via [reflection].

This trait uses the [`Reflect`] trait to allow implementors to have their fields
be dynamically addressed by both name and index.

When using [`#[derive(Reflect)]`](derive@crate::Reflect) on a standard struct,
this trait will be automatically implemented.
This goes for [unit structs] as well.

# Example

```
use bevy_reflect::{PartialReflect, Reflect, structs::Struct};

#[derive(Reflect)]
struct Foo {
    bar: u32,
}

let foo = Foo { bar: 123 };

assert_eq!(foo.field_len(), 1);
assert_eq!(foo.name_at(0), Some("bar"));

let field: &dyn PartialReflect = foo.field("bar").unwrap();
assert_eq!(field.try_downcast_ref::<u32>(), Some(&123));
```

[struct-like]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html
[reflection]: crate
[unit structs]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html#unit-like-structs-without-any-fields

**Methods:**

- `field`: Gets a reference to the value of the field named `name` as a `&dyn
- `field_mut`: Gets a mutable reference to the value of the field named `name` as a
- `field_at`: Gets a reference to the value of the field with index `index` as a
- `field_at_mut`: Gets a mutable reference to the value of the field with index `index`
- `name_at`: Gets the name of the field with index `index`.
- `index_of_name`: Gets the index of the field with the given name.
- `field_len`: Returns the number of fields in the struct.
- `iter_fields`: Returns an iterator over the values of the reflectable fields for this struct.
- `to_dynamic_struct`: Creates a new [`DynamicStruct`] from this struct.
- `get_represented_struct_info`: Will return `None` if [`TypeInfo`] is not available.



## bevy_reflect::structs::StructInfo

*Struct*

A container for compile-time named struct info.

**Methods:**

- `fn new<T>(fields: &[NamedField]) -> Self` - Create a new [`StructInfo`].
- `fn with_custom_attributes(self: Self, custom_attributes: CustomAttributes) -> Self` - Sets the custom attributes for this struct.
- `fn field_names(self: &Self) -> &[&'static str]` - A slice containing the names of all fields in order.
- `fn field(self: &Self, name: &str) -> Option<&NamedField>` - Get the field with the given name.
- `fn field_at(self: &Self, index: usize) -> Option<&NamedField>` - Get the field at the given index.
- `fn index_of(self: &Self, name: &str) -> Option<usize>` - Get the index of the field with the given name.
- `fn iter(self: &Self) -> Iter<NamedField>` - Iterate over the fields of this struct.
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

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_reflect::structs::struct_debug

*Function*

The default debug formatter for [`Struct`] types.

# Example
```
use bevy_reflect::Reflect;
#[derive(Reflect)]
struct MyStruct {
  foo: usize
}

let my_struct: &dyn Reflect = &MyStruct { foo: 123 };
println!("{:#?}", my_struct);

// Output:

// MyStruct {
//   foo: 123,
// }
```

```rust
fn struct_debug(dyn_struct: &dyn Struct, f: & mut core::Formatter) -> core::fmt::Result
```



## bevy_reflect::structs::struct_partial_cmp

*Function*

Lexicographically compares two [`Struct`] values and returns their ordering.

Returns [`None`] if the comparison couldn't be performed (e.g., kinds mismatch
or an element comparison returns `None`).

```rust
fn struct_partial_cmp(a: &dyn Struct, b: &dyn PartialReflect) -> Option<::core::cmp::Ordering>
```



## bevy_reflect::structs::struct_partial_eq

*Function*

Compares a [`Struct`] with a [`PartialReflect`] value.

Returns true if and only if all of the following are true:
- `b` is a struct;
- For each field in `a`, `b` contains a field with the same name and
  [`PartialReflect::reflect_partial_eq`] returns `Some(true)` for the two field
  values.

Returns [`None`] if the comparison couldn't even be performed.

```rust
fn struct_partial_eq(a: &dyn Struct, b: &dyn PartialReflect) -> Option<bool>
```



