**wgsl_types > tplt**

# Module: tplt

## Contents

**Structs**

- [`AccelerationStructureTags`](#accelerationstructuretags)
- [`ArrayTemplate`](#arraytemplate)
- [`AtomicTemplate`](#atomictemplate)
- [`BindingArrayTemplate`](#bindingarraytemplate)
- [`BitcastTemplate`](#bitcasttemplate)
- [`MatTemplate`](#mattemplate)
- [`PtrTemplate`](#ptrtemplate)
- [`TextureTemplate`](#texturetemplate)
- [`VecTemplate`](#vectemplate)

**Enums**

- [`TpltParam`](#tpltparam) - A single template parameter.

---

## wgsl_types::tplt::AccelerationStructureTags

*Struct*

**Methods:**

- `fn new(tags: Vec<AccelerationStructureTag>) -> Self`
- `fn parse(tplt: &[TpltParam]) -> Result<Self, crate::Error>`
- `fn tags(self: &Self) -> &[AccelerationStructureTag]`

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_types::tplt::ArrayTemplate

*Struct*

**Methods:**

- `fn new(ty: Type, n: Option<usize>) -> Self`
- `fn parse(tplt: &[TpltParam]) -> Result<ArrayTemplate, crate::Error>`
- `fn ty(self: &Self) -> Type`
- `fn inner_ty(self: &Self) -> Type`
- `fn n(self: &Self) -> Option<usize>`



## wgsl_types::tplt::AtomicTemplate

*Struct*

**Fields:**
- `ty: crate::Type`

**Methods:**

- `fn parse(tplt: &[TpltParam]) -> Result<AtomicTemplate, crate::Error>`
- `fn ty(self: &Self) -> Type`
- `fn inner_ty(self: &Self) -> Type`



## wgsl_types::tplt::BindingArrayTemplate

*Struct*

**Methods:**

- `fn parse(tplt: &[TpltParam]) -> Result<BindingArrayTemplate, crate::Error>`
- `fn ty(self: &Self) -> Type`
- `fn inner_ty(self: &Self) -> Type`
- `fn n(self: &Self) -> Option<usize>`



## wgsl_types::tplt::BitcastTemplate

*Struct*

**Methods:**

- `fn parse(tplt: &[TpltParam]) -> Result<BitcastTemplate, crate::Error>`
- `fn ty(self: &Self) -> &Type`



## wgsl_types::tplt::MatTemplate

*Struct*

**Methods:**

- `fn parse(tplt: &[TpltParam]) -> Result<MatTemplate, crate::Error>`
- `fn ty(self: &Self, c: u8, r: u8) -> Type`
- `fn inner_ty(self: &Self) -> &Type`



## wgsl_types::tplt::PtrTemplate

*Struct*

**Fields:**
- `space: crate::AddressSpace`
- `ty: crate::Type`
- `access: crate::AccessMode`

**Methods:**

- `fn parse(tplt: &[TpltParam]) -> Result<PtrTemplate, crate::Error>`
- `fn ty(self: &Self) -> Type`



## wgsl_types::tplt::TextureTemplate

*Struct*

**Methods:**

- `fn parse(name: &str, tplt: &[TpltParam]) -> Result<TextureTemplate, crate::Error>`
- `fn ty(self: &Self) -> TextureType`



## wgsl_types::tplt::TpltParam

*Enum*

A single template parameter.

**Variants:**
- `Type(crate::Type)`
- `Instance(crate::Instance)`
- `Enumerant(crate::Enumerant)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_types::tplt::VecTemplate

*Struct*

**Methods:**

- `fn new_unchecked(ty: Type) -> Self`
- `fn parse(tplt: &[TpltParam]) -> Result<VecTemplate, crate::Error>`
- `fn ty(self: &Self, n: u8) -> Type`
- `fn inner_ty(self: &Self) -> &Type`



