**bevy_reflect > kind**

# Module: kind

## Contents

**Structs**

- [`ReflectKindMismatchError`](#reflectkindmismatcherror) - Caused when a type was expected to be of a certain [kind], but was not.

**Enums**

- [`ReflectKind`](#reflectkind) - An enumeration of the "kinds" of a reflected type.
- [`ReflectMut`](#reflectmut) - A mutable enumeration of ["kinds"] of a reflected type.
- [`ReflectOwned`](#reflectowned) - An owned enumeration of ["kinds"] of a reflected type.
- [`ReflectRef`](#reflectref) - An immutable enumeration of ["kinds"] of a reflected type.

---

## bevy_reflect::kind::ReflectKind

*Enum*

An enumeration of the "kinds" of a reflected type.

Each kind corresponds to a specific reflection trait,
such as [`Struct`] or [`List`],
which itself corresponds to the kind or structure of a type.

A [`ReflectKind`] is obtained via [`PartialReflect::reflect_kind`],
or via [`ReflectRef::kind`],[`ReflectMut::kind`] or [`ReflectOwned::kind`].

**Variants:**
- `Struct` - A [struct-like] type.
- `TupleStruct` - A [tuple-struct-like] type.
- `Tuple` - A [tuple-like] type.
- `List` - A [list-like] type.
- `Array` - An [array-like] type.
- `Map` - A [map-like] type.
- `Set` - A [set-like] type.
- `Enum` - An [enum-like] type.
- `Opaque` - An opaque type.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(value: ReflectOwned) -> Self`
- **From**
  - `fn from(value: ReflectMut) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: ReflectRef) -> Self`



## bevy_reflect::kind::ReflectKindMismatchError

*Struct*

Caused when a type was expected to be of a certain [kind], but was not.

[kind]: ReflectKind

**Fields:**
- `expected: ReflectKind` - Expected kind.
- `received: ReflectKind` - Received kind.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_reflect::kind::ReflectMut

*Enum*

A mutable enumeration of ["kinds"] of a reflected type.

Each variant contains a trait object with methods specific to a kind of
type.

A [`ReflectMut`] is obtained via [`PartialReflect::reflect_mut`].

["kinds"]: ReflectKind

**Generic Parameters:**
- 'a

**Variants:**
- `Struct(&'a  mut dyn Struct)` - A mutable reference to a [struct-like] type.
- `TupleStruct(&'a  mut dyn TupleStruct)` - A mutable reference to a [tuple-struct-like] type.
- `Tuple(&'a  mut dyn Tuple)` - A mutable reference to a [tuple-like] type.
- `List(&'a  mut dyn List)` - A mutable reference to a [list-like] type.
- `Array(&'a  mut dyn Array)` - A mutable reference to an [array-like] type.
- `Map(&'a  mut dyn Map)` - A mutable reference to a [map-like] type.
- `Set(&'a  mut dyn Set)` - A mutable reference to a [set-like] type.
- `Enum(&'a  mut dyn Enum)` - A mutable reference to an [enum-like] type.
- `Opaque(&'a  mut dyn PartialReflect)` - A mutable reference to an [opaque] type.

**Methods:**

- `fn kind(self: &Self) -> ReflectKind` - Returns the "kind" of this reflected type without any information.
- `fn as_struct(self: Self) -> Result<&'a  mut dyn Struct, ReflectKindMismatchError>` - Attempts a cast to a [`Struct`] trait object.
- `fn as_tuple_struct(self: Self) -> Result<&'a  mut dyn TupleStruct, ReflectKindMismatchError>` - Attempts a cast to a [`TupleStruct`] trait object.
- `fn as_tuple(self: Self) -> Result<&'a  mut dyn Tuple, ReflectKindMismatchError>` - Attempts a cast to a [`Tuple`] trait object.
- `fn as_list(self: Self) -> Result<&'a  mut dyn List, ReflectKindMismatchError>` - Attempts a cast to a [`List`] trait object.
- `fn as_array(self: Self) -> Result<&'a  mut dyn Array, ReflectKindMismatchError>` - Attempts a cast to a [`Array`] trait object.
- `fn as_map(self: Self) -> Result<&'a  mut dyn Map, ReflectKindMismatchError>` - Attempts a cast to a [`Map`] trait object.
- `fn as_set(self: Self) -> Result<&'a  mut dyn Set, ReflectKindMismatchError>` - Attempts a cast to a [`Set`] trait object.
- `fn as_enum(self: Self) -> Result<&'a  mut dyn Enum, ReflectKindMismatchError>` - Attempts a cast to a [`Enum`] trait object.
- `fn as_opaque(self: Self) -> Result<&'a  mut dyn PartialReflect, ReflectKindMismatchError>` - Attempts a cast to a [`PartialReflect`] trait object.



## bevy_reflect::kind::ReflectOwned

*Enum*

An owned enumeration of ["kinds"] of a reflected type.

Each variant contains a trait object with methods specific to a kind of
type.

A [`ReflectOwned`] is obtained via [`PartialReflect::reflect_owned`].

["kinds"]: ReflectKind

**Variants:**
- `Struct(alloc::boxed::Box<dyn Struct>)` - An owned [struct-like] type.
- `TupleStruct(alloc::boxed::Box<dyn TupleStruct>)` - An owned [tuple-struct-like] type.
- `Tuple(alloc::boxed::Box<dyn Tuple>)` - An owned [tuple-like] type.
- `List(alloc::boxed::Box<dyn List>)` - An owned [list-like] type.
- `Array(alloc::boxed::Box<dyn Array>)` - An owned [array-like] type.
- `Map(alloc::boxed::Box<dyn Map>)` - An owned [map-like] type.
- `Set(alloc::boxed::Box<dyn Set>)` - An owned [set-like] type.
- `Enum(alloc::boxed::Box<dyn Enum>)` - An owned [enum-like] type.
- `Opaque(alloc::boxed::Box<dyn PartialReflect>)` - An owned [opaque] type.

**Methods:**

- `fn kind(self: &Self) -> ReflectKind` - Returns the "kind" of this reflected type without any information.
- `fn into_struct(self: Self) -> Result<Box<dyn Struct>, ReflectKindMismatchError>` - Attempts a cast to a [`Struct`] trait object.
- `fn into_tuple_struct(self: Self) -> Result<Box<dyn TupleStruct>, ReflectKindMismatchError>` - Attempts a cast to a [`TupleStruct`] trait object.
- `fn into_tuple(self: Self) -> Result<Box<dyn Tuple>, ReflectKindMismatchError>` - Attempts a cast to a [`Tuple`] trait object.
- `fn into_list(self: Self) -> Result<Box<dyn List>, ReflectKindMismatchError>` - Attempts a cast to a [`List`] trait object.
- `fn into_array(self: Self) -> Result<Box<dyn Array>, ReflectKindMismatchError>` - Attempts a cast to a [`Array`] trait object.
- `fn into_map(self: Self) -> Result<Box<dyn Map>, ReflectKindMismatchError>` - Attempts a cast to a [`Map`] trait object.
- `fn into_set(self: Self) -> Result<Box<dyn Set>, ReflectKindMismatchError>` - Attempts a cast to a [`Set`] trait object.
- `fn into_enum(self: Self) -> Result<Box<dyn Enum>, ReflectKindMismatchError>` - Attempts a cast to a [`Enum`] trait object.
- `fn into_value(self: Self) -> Result<Box<dyn PartialReflect>, ReflectKindMismatchError>` - Attempts a cast to a [`PartialReflect`] trait object.



## bevy_reflect::kind::ReflectRef

*Enum*

An immutable enumeration of ["kinds"] of a reflected type.

Each variant contains a trait object with methods specific to a kind of
type.

A [`ReflectRef`] is obtained via [`PartialReflect::reflect_ref`].

["kinds"]: ReflectKind

**Generic Parameters:**
- 'a

**Variants:**
- `Struct(&'a dyn Struct)` - An immutable reference to a [struct-like] type.
- `TupleStruct(&'a dyn TupleStruct)` - An immutable reference to a [tuple-struct-like] type.
- `Tuple(&'a dyn Tuple)` - An immutable reference to a [tuple-like] type.
- `List(&'a dyn List)` - An immutable reference to a [list-like] type.
- `Array(&'a dyn Array)` - An immutable reference to an [array-like] type.
- `Map(&'a dyn Map)` - An immutable reference to a [map-like] type.
- `Set(&'a dyn Set)` - An immutable reference to a [set-like] type.
- `Enum(&'a dyn Enum)` - An immutable reference to an [enum-like] type.
- `Opaque(&'a dyn PartialReflect)` - An immutable reference to an [opaque] type.

**Methods:**

- `fn kind(self: &Self) -> ReflectKind` - Returns the "kind" of this reflected type without any information.
- `fn as_struct(self: Self) -> Result<&'a dyn Struct, ReflectKindMismatchError>` - Attempts a cast to a [`Struct`] trait object.
- `fn as_tuple_struct(self: Self) -> Result<&'a dyn TupleStruct, ReflectKindMismatchError>` - Attempts a cast to a [`TupleStruct`] trait object.
- `fn as_tuple(self: Self) -> Result<&'a dyn Tuple, ReflectKindMismatchError>` - Attempts a cast to a [`Tuple`] trait object.
- `fn as_list(self: Self) -> Result<&'a dyn List, ReflectKindMismatchError>` - Attempts a cast to a [`List`] trait object.
- `fn as_array(self: Self) -> Result<&'a dyn Array, ReflectKindMismatchError>` - Attempts a cast to a [`Array`] trait object.
- `fn as_map(self: Self) -> Result<&'a dyn Map, ReflectKindMismatchError>` - Attempts a cast to a [`Map`] trait object.
- `fn as_set(self: Self) -> Result<&'a dyn Set, ReflectKindMismatchError>` - Attempts a cast to a [`Set`] trait object.
- `fn as_enum(self: Self) -> Result<&'a dyn Enum, ReflectKindMismatchError>` - Attempts a cast to a [`Enum`] trait object.
- `fn as_opaque(self: Self) -> Result<&'a dyn PartialReflect, ReflectKindMismatchError>` - Attempts a cast to a [`PartialReflect`] trait object.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`



