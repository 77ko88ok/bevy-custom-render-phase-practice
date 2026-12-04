**bevy_reflect > std_traits**

# Module: std_traits

## Contents

**Structs**

- [`ReflectAdd`](#reflectadd) - A struct used to perform addition on reflected values.
- [`ReflectAddAssign`](#reflectaddassign) - A struct used to perform addition assignment on reflected values.
- [`ReflectDefault`](#reflectdefault) - A struct used to provide the default value of a type.
- [`ReflectDiv`](#reflectdiv) - A struct used to perform division on reflected values.
- [`ReflectDivAssign`](#reflectdivassign) - A struct used to perform division assignment on reflected values.
- [`ReflectMul`](#reflectmul) - A struct used to perform multiplication on reflected values.
- [`ReflectMulAssign`](#reflectmulassign) - A struct used to perform multiplication assignment on reflected values.
- [`ReflectRem`](#reflectrem) - A struct used to perform remainder on reflected values.
- [`ReflectRemAssign`](#reflectremassign) - A struct used to perform remainder assignment on reflected values.
- [`ReflectSub`](#reflectsub) - A struct used to perform subtraction on reflected values.
- [`ReflectSubAssign`](#reflectsubassign) - A struct used to perform subtraction assignment on reflected values.

---

## bevy_reflect::std_traits::ReflectAdd

*Struct*

A struct used to perform addition on reflected values.

A [`ReflectAdd`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `add: fn(...)` - Function pointer implementing [`ReflectAdd::add()`].

**Methods:**

- `fn add(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>` - Adds two reflected values together, returning the result as a new reflected value.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::std_traits::ReflectAddAssign

*Struct*

A struct used to perform addition assignment on reflected values.

A [`ReflectAddAssign`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `add_assign: fn(...)` - Function pointer implementing [`ReflectAddAssign::add_assign()`].

**Methods:**

- `fn add_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>` - Adds a reflected value to another reflected value in place.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::std_traits::ReflectDefault

*Struct*

A struct used to provide the default value of a type.

A [`ReflectDefault`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Methods:**

- `fn default(self: &Self) -> Box<dyn Reflect>` - Returns the default value for a type.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::std_traits::ReflectDiv

*Struct*

A struct used to perform division on reflected values.

A [`ReflectDiv`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `div: fn(...)` - Function pointer implementing [`ReflectDiv::div()`].

**Methods:**

- `fn div(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>` - Divides two reflected values, returning the result as a new reflected value.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::std_traits::ReflectDivAssign

*Struct*

A struct used to perform division assignment on reflected values.

A [`ReflectDivAssign`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `div_assign: fn(...)` - Function pointer implementing [`ReflectDivAssign::div_assign()`].

**Methods:**

- `fn div_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>` - Divides a reflected value by another reflected value in place.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::std_traits::ReflectMul

*Struct*

A struct used to perform multiplication on reflected values.

A [`ReflectMul`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `mul: fn(...)` - Function pointer implementing [`ReflectMul::mul()`].

**Methods:**

- `fn mul(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>` - Multiplies two reflected values, returning the result as a new reflected value.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::std_traits::ReflectMulAssign

*Struct*

A struct used to perform multiplication assignment on reflected values.

A [`ReflectMulAssign`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `mul_assign: fn(...)` - Function pointer implementing [`ReflectMulAssign::mul_assign()`].

**Methods:**

- `fn mul_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>` - Multiplies a reflected value by another reflected value in place.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_reflect::std_traits::ReflectRem

*Struct*

A struct used to perform remainder on reflected values.

A [`ReflectRem`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `rem: fn(...)` - Function pointer implementing [`ReflectRem::rem()`].

**Methods:**

- `fn rem(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>` - Computes the remainder of two reflected values, returning the result as

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_reflect::std_traits::ReflectRemAssign

*Struct*

A struct used to perform remainder assignment on reflected values.

A [`ReflectRemAssign`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `rem_assign: fn(...)` - Function pointer implementing [`ReflectRemAssign::rem_assign()`].

**Methods:**

- `fn rem_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>` - Computes the remainder of a reflected value by another reflected value in place.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_reflect::std_traits::ReflectSub

*Struct*

A struct used to perform subtraction on reflected values.

A [`ReflectSub`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `sub: fn(...)` - Function pointer implementing [`ReflectSub::sub()`].

**Methods:**

- `fn sub(self: &Self, a: Box<dyn PartialReflect>, b: Box<dyn PartialReflect>) -> Result<Box<dyn Reflect>, (Box<dyn PartialReflect>, Box<dyn PartialReflect>)>` - Subtracts two reflected values, returning the result as a new reflected value.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::std_traits::ReflectSubAssign

*Struct*

A struct used to perform subtraction assignment on reflected values.

A [`ReflectSubAssign`] for type `T` can be obtained via [`CreateTypeData::create_type_data`].

**Fields:**
- `sub_assign: fn(...)` - Function pointer implementing [`ReflectSubAssign::sub_assign()`].

**Methods:**

- `fn sub_assign(self: &Self, a: & mut dyn Reflect, b: Box<dyn PartialReflect>) -> Result<(), Option<Box<dyn PartialReflect>>>` - Subtracts a reflected value from another reflected value in place.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



