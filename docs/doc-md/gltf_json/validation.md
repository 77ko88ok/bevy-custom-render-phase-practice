**gltf_json > validation**

# Module: validation

## Contents

**Structs**

- [`USize64`](#usize64) - Validates the suitability of 64-bit byte offsets/sizes on 32-bit systems.

**Enums**

- [`Checked`](#checked) - Specifies a type that has been pre-validated during deserialization or otherwise.
- [`Error`](#error) - Specifies what kind of error occured during validation.

**Traits**

- [`Validate`](#validate) - Trait for validating glTF JSON data so that the library can function without panicking.

---

## gltf_json::validation::Checked

*Enum*

Specifies a type that has been pre-validated during deserialization or otherwise.

**Generic Parameters:**
- T

**Variants:**
- `Valid(T)` - The item is valid.
- `Invalid` - The item is invalid.

**Methods:**

- `fn as_ref(self: &Self) -> Checked<&T>` - Converts from `Checked<T>` to `Checked<&T>`.
- `fn unwrap(self: Self) -> T` - Takes ownership of the contained item if it is `Valid`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &Root, path: P, report: & mut R)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ToString**
  - `fn to_string(self: &Self) -> String`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`



## gltf_json::validation::Error

*Enum*

Specifies what kind of error occured during validation.

**Variants:**
- `IndexOutOfBounds` - An index was found to be out of bounds.
- `Invalid` - An invalid value was identified.
- `Missing` - Some required data has been omitted.
- `Oversize` - A memory size or offset exceeds the system limits.
- `Unsupported` - One of more required extensions is not supported by this crate version.

**Traits:** Copy, Error, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## gltf_json::validation::USize64

*Struct*

Validates the suitability of 64-bit byte offsets/sizes on 32-bit systems.

**Tuple Struct**: `(u64)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: u64) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: usize) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &Root, path: P, report: & mut R)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## gltf_json::validation::Validate

*Trait*

Trait for validating glTF JSON data so that the library can function without panicking.

**Methods:**

- `validate`: Validates the invariants required for the library to function safely.



