**bevy_reflect > path**

# Module: path

## Contents

**Modules**

- [`access`](#access) - Representation for individual element accesses within a path.

**Structs**

- [`OffsetAccess`](#offsetaccess) - An [`Access`] combined with an `offset` for more helpful error reporting.
- [`ParsedPath`](#parsedpath) - A pre-parsed path to an element within a type.

**Enums**

- [`ReflectPathError`](#reflectpatherror) - An error returned from a failed path string query.

**Traits**

- [`GetPath`](#getpath) - A trait which allows nested [`Reflect`] values to be retrieved with path strings.
- [`ReflectPath`](#reflectpath) - Something that can be interpreted as a reflection path in [`GetPath`].

---

## bevy_reflect::path::GetPath

*Trait*

A trait which allows nested [`Reflect`] values to be retrieved with path strings.

Using these functions repeatedly with the same string requires parsing the string every time.
To avoid this cost, it's recommended to construct a [`ParsedPath`] instead.

# Syntax

## Structs

Field paths for [`Struct`] elements use the standard Rust field access syntax of
dot and field name: `.field_name`.

Additionally, struct fields may be accessed by their index within the struct's definition.
This is accomplished by using the hash symbol (`#`) in place of the standard dot: `#0`.

Accessing a struct's field by index can speed up fetches at runtime due to the removed
need for string matching.
And while this can be more performant, it's best to keep in mind the tradeoffs when
utilizing such optimizations.
For example, this can result in fairly fragile code as the string paths will need to be
kept in sync with the struct definitions since the order of fields could be easily changed.
Because of this, storing these kinds of paths in persistent storage (i.e. game assets)
is strongly discouraged.

Note that a leading dot (`.`) or hash (`#`) token is implied for the first item in a path,
and may therefore be omitted.

Additionally, an empty path may be used to get the struct itself.

### Example
```
# use bevy_reflect::{GetPath, Reflect};
#[derive(Reflect, PartialEq, Debug)]
struct MyStruct {
  value: u32
}

let my_struct = MyStruct { value: 123 };
// Access via field name
assert_eq!(my_struct.path::<u32>(".value").unwrap(), &123);
// Access via field index
assert_eq!(my_struct.path::<u32>("#0").unwrap(), &123);
// Access self
assert_eq!(*my_struct.path::<MyStruct>("").unwrap(), my_struct);
```

## Tuples and Tuple Structs

[`Tuple`] and [`TupleStruct`] elements also follow a conventional Rust syntax.
Fields are accessed with a dot and the field index: `.0`.

Note that a leading dot (`.`) token is implied for the first item in a path,
and may therefore be omitted.

### Example
```
# use bevy_reflect::{GetPath, Reflect};
#[derive(Reflect)]
struct MyTupleStruct(u32);

let my_tuple_struct = MyTupleStruct(123);
assert_eq!(my_tuple_struct.path::<u32>(".0").unwrap(), &123);
```

## Lists and Arrays

[`List`] and [`Array`] elements are accessed with brackets: `[0]`.

### Example
```
# use bevy_reflect::{GetPath};
let my_list: Vec<u32> = vec![1, 2, 3];
assert_eq!(my_list.path::<u32>("[2]").unwrap(), &3);
```

## Enums

Pathing for [`Enum`] elements works a bit differently than in normal Rust.
Usually, you would need to pattern match an enum, branching off on the desired variants.
Paths used by this trait do not have any pattern matching capabilities;
instead, they assume the variant is already known ahead of time.

The syntax used, therefore, depends on the variant being accessed:
- Struct variants use the struct syntax (outlined above)
- Tuple variants use the tuple syntax (outlined above)
- Unit variants have no fields to access

If the variant cannot be known ahead of time, the path will need to be split up
and proper enum pattern matching will need to be handled manually.

### Example
```
# use bevy_reflect::{GetPath, Reflect};
#[derive(Reflect)]
enum MyEnum {
  Unit,
  Tuple(bool),
  Struct {
    value: u32
  }
}

let tuple_variant = MyEnum::Tuple(true);
assert_eq!(tuple_variant.path::<bool>(".0").unwrap(), &true);

let struct_variant = MyEnum::Struct { value: 123 };
// Access via field name
assert_eq!(struct_variant.path::<u32>(".value").unwrap(), &123);
// Access via field index
assert_eq!(struct_variant.path::<u32>("#0").unwrap(), &123);

// Error: Expected struct variant
assert!(matches!(tuple_variant.path::<u32>(".value"), Err(_)));
```

# Chaining

Using the aforementioned syntax, path items may be chained one after another
to create a full path to a nested element.

## Example
```
# use bevy_reflect::{GetPath, Reflect};
#[derive(Reflect)]
struct MyStruct {
  value: Vec<Option<u32>>
}

let my_struct = MyStruct {
  value: vec![None, None, Some(123)],
};
assert_eq!(
  my_struct.path::<u32>(".value[2].0").unwrap(),
  &123,
);
```

[`Struct`]: crate::structs::Struct
[`Tuple`]: crate::tuple::Tuple
[`TupleStruct`]: crate::tuple_struct::TupleStruct
[`List`]: crate::list::List
[`Array`]: crate::array::Array
[`Enum`]: crate::enums::Enum

**Methods:**

- `reflect_path`: Returns a reference to the value specified by `path`.
- `reflect_path_mut`: Returns a mutable reference to the value specified by `path`.
- `path`: Returns a statically typed reference to the value specified by `path`.
- `path_mut`: Returns a statically typed mutable reference to the value specified by `path`.



## bevy_reflect::path::OffsetAccess

*Struct*

An [`Access`] combined with an `offset` for more helpful error reporting.

**Fields:**
- `access: Access<'static>` - The [`Access`] itself.
- `offset: Option<usize>` - A character offset in the string the path was parsed from.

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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(access: Access<'static>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_reflect::path::ParsedPath

*Struct*

A pre-parsed path to an element within a type.

This struct can be constructed manually from its [`Access`]es or with
the [parse](ParsedPath::parse) method.

This struct may be used like [`GetPath`] but removes the cost of parsing the path
string at each element access.

It's recommended to use this in place of [`GetPath`] when the path string is
unlikely to be changed and will be accessed repeatedly.

## Examples

Parsing a [`&'static str`](str):
```
# use bevy_reflect::ParsedPath;
let my_static_string: &'static str = "bar#0.1[2].0";
// Breakdown:
//   "bar" - Access struct field named "bar"
//   "#0" - Access struct field at index 0
//   ".1" - Access tuple struct field at index 1
//   "[2]" - Access list element at index 2
//   ".0" - Access tuple variant field at index 0
let my_path = ParsedPath::parse_static(my_static_string);
```
Parsing a non-static [`&str`](str):
```
# use bevy_reflect::ParsedPath;
let my_string = String::from("bar#0.1[2].0");
// Breakdown:
//   "bar" - Access struct field named "bar"
//   "#0" - Access struct field at index 0
//   ".1" - Access tuple struct field at index 1
//   "[2]" - Access list element at index 2
//   ".0" - Access tuple variant field at index 0
let my_path = ParsedPath::parse(&my_string);
```
Manually constructing a [`ParsedPath`]:
```
# use std::borrow::Cow;
# use bevy_reflect::access::Access;
# use bevy_reflect::ParsedPath;
let path_elements = [
    Access::Field(Cow::Borrowed("bar")),
    Access::FieldIndex(0),
    Access::TupleIndex(1),
    Access::ListIndex(2),
    Access::TupleIndex(1),
];
let my_path = ParsedPath::from(path_elements);
```

**Tuple Struct**: `(alloc::vec::Vec<OffsetAccess>)`

**Methods:**

- `fn empty() -> Self` - Create a new, empty [`ParsedPath`]. This path won't perform any accesses, returning a
- `fn parse(string: &str) -> Result<Self, ReflectPathError>` - Parses a [`ParsedPath`] from a string.
- `fn parse_static(string: &'static str) -> Result<Self, ReflectPathError<'static>>` - Similar to [`Self::parse`] but only works on `&'static str`
- `fn push_field<impl Into<Cow<'static, str>>>(self: & mut Self, field: impl Trait) -> & mut Self` - Append a field access to the end of the path.
- `fn push_field_static(self: & mut Self, field: &'static str) -> & mut Self` - Similar to [`Self::push_field`] but only works on `&'static str`
- `fn push_field_index(self: & mut Self, idx: usize) -> & mut Self` - Append a field index access to the end of the path.
- `fn push_list_index(self: & mut Self, idx: usize) -> & mut Self` - Append a list access to the end of the path.
- `fn push_tuple_index(self: & mut Self, idx: usize) -> & mut Self` - Append a tuple index access to the end of the path.
- `fn join(self: &Self, other: &Self) -> ParsedPath` - Join two paths, chaining their accesses. This will produce a new [`ParsedPath`] that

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
- **From**
  - `fn from(value: Vec<Access<'static>>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: Vec<OffsetAccess>) -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **From**
  - `fn from(value: [OffsetAccess; N]) -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut <Self as >::Output`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **From**
  - `fn from(value: [Access<'static>; N]) -> Self`
- **TryFrom**
  - `fn try_from(value: &'a str) -> Result<Self, <Self as >::Error>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Index**
  - `fn index(self: &Self, index: usize) -> &<Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## bevy_reflect::path::ReflectPath

*Trait*

Something that can be interpreted as a reflection path in [`GetPath`].

**Methods:**

- `reflect_element`: Gets a reference to the specified element on the given [`Reflect`] object.
- `reflect_element_mut`: Gets a mutable reference to the specified element on the given [`Reflect`] object.
- `element`: Gets a `&T` to the specified element on the given [`Reflect`] object.
- `element_mut`: Gets a `&mut T` to the specified element on the given [`Reflect`] object.



## bevy_reflect::path::ReflectPathError

*Enum*

An error returned from a failed path string query.

**Generic Parameters:**
- 'a

**Variants:**
- `InvalidAccess(AccessError<'a>)` - An error caused by trying to access a path that's not able to be accessed,
- `InvalidDowncast` - An error that occurs when a type cannot downcast to a given type.
- `ParseError{ offset: usize, path: &'a str, error: ParseError<'a> }` - An error caused by an invalid path string that couldn't be parsed.

**Traits:** Eq

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(value: AccessError<'a>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## Module: access

Representation for individual element accesses within a path.



