**typewit > const_marker**

# Module: const_marker

## Contents

**Structs**

- [`Bool`](#bool) - Marker type for passing `const VAL: bool` as a type parameter.
- [`Char`](#char) - Marker type for passing `const VAL: char` as a type parameter.
- [`I128`](#i128) - Marker type for passing `const VAL: i128` as a type parameter.
- [`I16`](#i16) - Marker type for passing `const VAL: i16` as a type parameter.
- [`I32`](#i32) - Marker type for passing `const VAL: i32` as a type parameter.
- [`I64`](#i64) - Marker type for passing `const VAL: i64` as a type parameter.
- [`I8`](#i8) - Marker type for passing `const VAL: i8` as a type parameter.
- [`Isize`](#isize) - Marker type for passing `const VAL: isize` as a type parameter.
- [`U128`](#u128) - Marker type for passing `const VAL: u128` as a type parameter.
- [`U16`](#u16) - Marker type for passing `const VAL: u16` as a type parameter.
- [`U32`](#u32) - Marker type for passing `const VAL: u32` as a type parameter.
- [`U64`](#u64) - Marker type for passing `const VAL: u64` as a type parameter.
- [`U8`](#u8) - Marker type for passing `const VAL: u8` as a type parameter.
- [`Usize`](#usize) - Marker type for passing `const VAL: usize` as a type parameter.

---

## typewit::const_marker::Bool

*Struct*

Marker type for passing `const VAL: bool` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 

 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: Bool<OTHER>) -> Result<TypeEq<Bool<VAL>, Bool<OTHER>>, TypeNe<Bool<VAL>, Bool<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: Bool<OTHER>) -> crate::TypeCmp<Bool<VAL>, Bool<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** Eq, Copy, ConstMarker

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &Bool<R>) -> Option<core::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, _: &Bool<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## typewit::const_marker::Char

*Struct*

Marker type for passing `const VAL: char` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 

 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: Char<OTHER>) -> Result<TypeEq<Char<VAL>, Char<OTHER>>, TypeNe<Char<VAL>, Char<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: Char<OTHER>) -> crate::TypeCmp<Char<VAL>, Char<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** Eq, ConstMarker, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &Char<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &Char<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## typewit::const_marker::I128

*Struct*

Marker type for passing `const VAL: i128` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::I128; 
 
assert_eq!(serde_json::from_str::<I128<1>>("1").unwrap(), I128::<1>); 
 
// trying to deserialize `I128<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<I128<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&I128::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&I128::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: I128<OTHER>) -> Result<TypeEq<I128<VAL>, I128<OTHER>>, TypeNe<I128<VAL>, I128<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: I128<OTHER>) -> crate::TypeCmp<I128<VAL>, I128<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** ConstMarker, Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &I128<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &I128<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`



## typewit::const_marker::I16

*Struct*

Marker type for passing `const VAL: i16` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::I16; 
 
assert_eq!(serde_json::from_str::<I16<1>>("1").unwrap(), I16::<1>); 
 
// trying to deserialize `I16<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<I16<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&I16::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&I16::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: I16<OTHER>) -> Result<TypeEq<I16<VAL>, I16<OTHER>>, TypeNe<I16<VAL>, I16<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: I16<OTHER>) -> crate::TypeCmp<I16<VAL>, I16<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** ConstMarker, Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, _: &I16<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &I16<R>) -> Option<core::cmp::Ordering>`



## typewit::const_marker::I32

*Struct*

Marker type for passing `const VAL: i32` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::I32; 
 
assert_eq!(serde_json::from_str::<I32<1>>("1").unwrap(), I32::<1>); 
 
// trying to deserialize `I32<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<I32<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&I32::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&I32::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: I32<OTHER>) -> Result<TypeEq<I32<VAL>, I32<OTHER>>, TypeNe<I32<VAL>, I32<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: I32<OTHER>) -> crate::TypeCmp<I32<VAL>, I32<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** ConstMarker, Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, _: &I32<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &I32<R>) -> Option<core::cmp::Ordering>`



## typewit::const_marker::I64

*Struct*

Marker type for passing `const VAL: i64` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::I64; 
 
assert_eq!(serde_json::from_str::<I64<1>>("1").unwrap(), I64::<1>); 
 
// trying to deserialize `I64<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<I64<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&I64::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&I64::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: I64<OTHER>) -> Result<TypeEq<I64<VAL>, I64<OTHER>>, TypeNe<I64<VAL>, I64<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: I64<OTHER>) -> crate::TypeCmp<I64<VAL>, I64<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** ConstMarker, Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &I64<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &I64<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## typewit::const_marker::I8

*Struct*

Marker type for passing `const VAL: i8` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::I8; 
 
assert_eq!(serde_json::from_str::<I8<1>>("1").unwrap(), I8::<1>); 
 
// trying to deserialize `I8<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<I8<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&I8::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&I8::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: I8<OTHER>) -> Result<TypeEq<I8<VAL>, I8<OTHER>>, TypeNe<I8<VAL>, I8<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: I8<OTHER>) -> crate::TypeCmp<I8<VAL>, I8<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** Eq, ConstMarker, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &I8<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &I8<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`



## typewit::const_marker::Isize

*Struct*

Marker type for passing `const VAL: isize` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::Isize; 
 
assert_eq!(serde_json::from_str::<Isize<1>>("1").unwrap(), Isize::<1>); 
 
// trying to deserialize `Isize<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<Isize<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&Isize::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&Isize::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: Isize<OTHER>) -> Result<TypeEq<Isize<VAL>, Isize<OTHER>>, TypeNe<Isize<VAL>, Isize<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: Isize<OTHER>) -> crate::TypeCmp<Isize<VAL>, Isize<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** ConstMarker, Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &Isize<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &Isize<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`



## typewit::const_marker::U128

*Struct*

Marker type for passing `const VAL: u128` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::U128; 
 
assert_eq!(serde_json::from_str::<U128<1>>("1").unwrap(), U128::<1>); 
 
// trying to deserialize `U128<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<U128<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&U128::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&U128::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: U128<OTHER>) -> Result<TypeEq<U128<VAL>, U128<OTHER>>, TypeNe<U128<VAL>, U128<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: U128<OTHER>) -> crate::TypeCmp<U128<VAL>, U128<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** Copy, Eq, ConstMarker

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &U128<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &U128<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`



## typewit::const_marker::U16

*Struct*

Marker type for passing `const VAL: u16` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::U16; 
 
assert_eq!(serde_json::from_str::<U16<1>>("1").unwrap(), U16::<1>); 
 
// trying to deserialize `U16<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<U16<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&U16::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&U16::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: U16<OTHER>) -> Result<TypeEq<U16<VAL>, U16<OTHER>>, TypeNe<U16<VAL>, U16<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: U16<OTHER>) -> crate::TypeCmp<U16<VAL>, U16<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** ConstMarker, Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, _: &U16<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &U16<R>) -> Option<core::cmp::Ordering>`



## typewit::const_marker::U32

*Struct*

Marker type for passing `const VAL: u32` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::U32; 
 
assert_eq!(serde_json::from_str::<U32<1>>("1").unwrap(), U32::<1>); 
 
// trying to deserialize `U32<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<U32<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&U32::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&U32::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: U32<OTHER>) -> Result<TypeEq<U32<VAL>, U32<OTHER>>, TypeNe<U32<VAL>, U32<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: U32<OTHER>) -> crate::TypeCmp<U32<VAL>, U32<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** Copy, ConstMarker, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &U32<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &U32<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## typewit::const_marker::U64

*Struct*

Marker type for passing `const VAL: u64` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::U64; 
 
assert_eq!(serde_json::from_str::<U64<1>>("1").unwrap(), U64::<1>); 
 
// trying to deserialize `U64<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<U64<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&U64::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&U64::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: U64<OTHER>) -> Result<TypeEq<U64<VAL>, U64<OTHER>>, TypeNe<U64<VAL>, U64<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: U64<OTHER>) -> crate::TypeCmp<U64<VAL>, U64<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** Copy, ConstMarker, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &U64<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &U64<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`



## typewit::const_marker::U8

*Struct*

Marker type for passing `const VAL: u8` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::U8; 
 
assert_eq!(serde_json::from_str::<U8<1>>("1").unwrap(), U8::<1>); 
 
// trying to deserialize `U8<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<U8<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&U8::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&U8::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: U8<OTHER>) -> Result<TypeEq<U8<VAL>, U8<OTHER>>, TypeNe<U8<VAL>, U8<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: U8<OTHER>) -> crate::TypeCmp<U8<VAL>, U8<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** ConstMarker, Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, _: &U8<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &U8<R>) -> Option<core::cmp::Ordering>`



## typewit::const_marker::Usize

*Struct*

Marker type for passing `const VAL: usize` as a type parameter.
# Serde compatibility
 
When the `"serde"` feature is enabled, 
this type is serialized/deserialized as the `VAL` const parameter.
 
```ignore
use typewit::const_marker::Usize; 
 
assert_eq!(serde_json::from_str::<Usize<1>>("1").unwrap(), Usize::<1>); 
 
// trying to deserialize `Usize<1>` from any value other than `1` produces an error 
assert!(serde_json::from_str::<Usize<1>>("0").is_err()); 
 
 
assert_eq!(serde_json::to_string(&Usize::<1>).unwrap(), "1"); 
 
assert_eq!(serde_json::to_string(&Usize::<92>).unwrap(), "92"); 
 
```
 

**Generic Parameters:**
- const VAL

**Unit Struct**

**Methods:**

- `fn eq<const OTHER>(self: Self, _other: Usize<OTHER>) -> Result<TypeEq<Usize<VAL>, Usize<OTHER>>, TypeNe<Usize<VAL>, Usize<OTHER>>>` - Compares `self` and `other` for equality.
- `fn equals<const OTHER>(self: Self, _other: Usize<OTHER>) -> crate::TypeCmp<Usize<VAL>, Usize<OTHER>>` - Compares `self` and `other` for equality.

**Traits:** Copy, Eq, ConstMarker

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &Usize<R>) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, _: &Usize<R>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`



