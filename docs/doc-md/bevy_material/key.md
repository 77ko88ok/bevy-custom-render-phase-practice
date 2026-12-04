**bevy_material > key**

# Module: key

## Contents

**Structs**

- [`ErasedMaterialKey`](#erasedmaterialkey)
- [`ErasedMaterialKeyVTable`](#erasedmaterialkeyvtable)
- [`ErasedMaterialPipelineKey`](#erasedmaterialpipelinekey)
- [`ErasedMeshPipelineKey`](#erasedmeshpipelinekey) - A type-erased mesh pipeline key, which stores the bits of the key as a `u64`.

---

## bevy_material::key::ErasedMaterialKey

*Struct*

**Methods:**

- `fn new<T>(material_key: T) -> Self`
- `fn to_key<T>(self: &Self) -> T`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_material::key::ErasedMaterialKeyVTable

*Struct*

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_material::key::ErasedMaterialPipelineKey

*Struct*

**Fields:**
- `mesh_key: ErasedMeshPipelineKey`
- `material_key: ErasedMaterialKey`
- `type_id: core::TypeId`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_material::key::ErasedMeshPipelineKey

*Struct*

A type-erased mesh pipeline key, which stores the bits of the key as a `u64`.

**Methods:**

- `fn new<T>(key: T) -> Self`
- `fn downcast<T>(self: &Self) -> T`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



