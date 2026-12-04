**wgsl_types > ty**

# Module: ty

## Contents

**Structs**

- [`StructMemberType`](#structmembertype)
- [`StructType`](#structtype)

**Enums**

- [`SamplerType`](#samplertype)
- [`TextureDimensions`](#texturedimensions)
- [`TextureType`](#texturetype)
- [`Type`](#type) - WGSL type.

**Traits**

- [`Ty`](#ty)

---

## wgsl_types::ty::SamplerType

*Enum*

**Variants:**
- `Sampler`
- `SamplerComparison`

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## wgsl_types::ty::StructMemberType

*Struct*

**Fields:**
- `name: String`
- `ty: Type`
- `size: Option<u32>`
- `align: Option<u32>`

**Methods:**

- `fn new(name: String, ty: Type) -> Self`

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



## wgsl_types::ty::StructType

*Struct*

**Fields:**
- `name: String`
- `members: Vec<StructMemberType>`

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



## wgsl_types::ty::TextureDimensions

*Enum*

**Variants:**
- `D1`
- `D2`
- `D3`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_types::ty::TextureType

*Enum*

**Variants:**
- `Sampled1D(SampledType)`
- `Sampled2D(SampledType)`
- `Sampled2DArray(SampledType)`
- `Sampled3D(SampledType)`
- `SampledCube(SampledType)`
- `SampledCubeArray(SampledType)`
- `Multisampled2D(SampledType)`
- `DepthMultisampled2D`
- `External`
- `Storage1D(TexelFormat, AccessMode)`
- `Storage2D(TexelFormat, AccessMode)`
- `Storage2DArray(TexelFormat, AccessMode)`
- `Storage3D(TexelFormat, AccessMode)`
- `Depth2D`
- `Depth2DArray`
- `DepthCube`
- `DepthCubeArray`
- `Sampled1DArray(SampledType)`
- `Storage1DArray(TexelFormat, AccessMode)`
- `Multisampled2DArray(SampledType)`

**Methods:**

- `fn dimensions(self: &Self) -> TextureDimensions`
- `fn sampled_type(self: &Self) -> Option<SampledType>`
- `fn channel_type(self: &Self) -> SampledType`
- `fn is_depth(self: &Self) -> bool` - NOTE: a `texture_depth_multisampled_2d` is *not* considered a depth texture.
- `fn is_storage(self: &Self) -> bool`
- `fn is_sampled(self: &Self) -> bool`
- `fn is_arrayed(self: &Self) -> bool`
- `fn is_multisampled(self: &Self) -> bool`
- `fn is_cube(self: &Self) -> bool`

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
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wgsl_types::ty::Ty

*Trait*

**Methods:**

- `ty`: get the type of an instance.
- `inner_ty`: get the inner type of an instance (not recursive).



## wgsl_types::ty::Type

*Enum*

WGSL type.

**Variants:**
- `Bool`
- `AbstractInt`
- `AbstractFloat`
- `I32`
- `U32`
- `F32`
- `F16`
- `Struct(Box<StructType>)`
- `Array(Box<Type>, Option<usize>)`
- `Vec(u8, Box<Type>)`
- `Mat(u8, u8, Box<Type>)`
- `Atomic(Box<Type>)`
- `Ptr(AddressSpace, Box<Type>, AccessMode)`
- `Ref(AddressSpace, Box<Type>, AccessMode)`
- `Texture(TextureType)`
- `Sampler(SamplerType)`
- `Unknown` - This variant is used by wgsl-analyzer and other type-checking tools when
- `I64`
- `U64`
- `F64`
- `BindingArray(Box<Type>, Option<usize>)`
- `RayQuery(Option<crate::tplt::AccelerationStructureTags>)`
- `AccelerationStructure(Option<crate::tplt::AccelerationStructureTags>)`

**Methods:**

- `fn op_ref(self: &Self) -> Result<Type, crate::Error>`
- `fn op_deref(self: &Self) -> Result<Type, crate::Error>`
- `fn is_convertible_to(self: &Self, ty: &Type) -> bool`
- `fn concretize(self: &Self) -> Self`
- `fn loaded(self: Self) -> Self` - Apply the load rule.
- `fn op_not(self: &Self) -> Result<Self, crate::Error>`
- `fn op_or(self: &Self, rhs: &Type) -> Result<Self, crate::Error>`
- `fn op_and(self: &Self, rhs: &Type) -> Result<Self, crate::Error>`
- `fn op_eq(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:
- `fn op_ne(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:
- `fn op_lt(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:
- `fn op_le(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:
- `fn op_gt(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:
- `fn op_ge(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:
- `fn is_scalar(self: &Self) -> bool` - Reference: <https://www.w3.org/TR/WGSL/#scalar>
- `fn is_numeric(self: &Self) -> bool` - Reference: <https://www.w3.org/TR/WGSL/#numeric-scalar>
- `fn is_integer(self: &Self) -> bool` - Reference: <https://www.w3.org/TR/WGSL/#integer-scalar>
- `fn is_signed(self: &Self) -> bool` - Is a signed numeric type.
- `fn is_float(self: &Self) -> bool` - Reference: <https://www.w3.org/TR/WGSL/#floating-point-types>
- `fn is_abstract(self: &Self) -> bool` - Reference: <https://www.w3.org/TR/WGSL/#abstract-types>
- `fn is_concrete(self: &Self) -> bool`
- `fn is_storable(self: &Self) -> bool` - Reference: <https://www.w3.org/TR/WGSL/#storable-types>
- `fn is_array(self: &Self) -> bool`
- `fn is_vec(self: &Self) -> bool`
- `fn is_i32(self: &Self) -> bool`
- `fn is_u32(self: &Self) -> bool`
- `fn is_f32(self: &Self) -> bool`
- `fn is_i64(self: &Self) -> bool`
- `fn is_u64(self: &Self) -> bool`
- `fn is_f64(self: &Self) -> bool`
- `fn is_bool(self: &Self) -> bool`
- `fn is_mat(self: &Self) -> bool`
- `fn is_abstract_int(self: &Self) -> bool`
- `fn unwrap_atomic(self: Self) -> Box<Type>`
- `fn unwrap_struct(self: Self) -> Box<StructType>`
- `fn unwrap_vec(self: Self) -> (u8, Box<Type>)`
- `fn size_of(self: &Self) -> Option<u32>` - Compute the size of the type.
- `fn min_size_of(self: &Self) -> Option<u32>` - Variant of [`Type::size_of`], but for runtime-sized arrays, it returns the minimum
- `fn align_of(self: &Self) -> Option<u32>` - Compute the alignment of the type.
- `fn op_neg(self: &Self) -> Result<Self, crate::Error>` - Valid operands:
- `fn op_add(self: &Self, rhs: &Type) -> Result<Self, crate::Error>` - Valid operands:
- `fn op_sub(self: &Self, rhs: &Type) -> Result<Self, crate::Error>` - Valid operands:
- `fn op_mul(self: &Self, rhs: &Type) -> Result<Self, crate::Error>` - Valid operands:
- `fn op_div(self: &Self, rhs: &Type) -> Result<Self, crate::Error>` - Valid operands:
- `fn op_rem(self: &Self, rhs: &Type) -> Result<Self, crate::Error>` - Valid operands:
- `fn op_bitnot(self: &Self) -> Result<Type, crate::Error>` - Valid operands:
- `fn op_bitor(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Note: this is both the "bitwise OR" and "logical OR" operator.
- `fn op_bitand(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Note: this is both the "bitwise AND" and "logical AND" operator.
- `fn op_bitxor(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:
- `fn op_shl(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:
- `fn op_shr(self: &Self, rhs: &Type) -> Result<Type, crate::Error>` - Valid operands:

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(value: StructType) -> Self`
- **From**
  - `fn from(value: SampledType) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ty**
  - `fn ty(self: &Self) -> Type`
  - `fn inner_ty(self: &Self) -> Type`
- **Convert**
  - `fn convert_to(self: &Self, ty: &Type) -> Option<Self>`
  - `fn convert_inner_to(self: &Self, ty: &Type) -> Option<Self>`
  - `fn concretize(self: &Self) -> Option<Self>`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



