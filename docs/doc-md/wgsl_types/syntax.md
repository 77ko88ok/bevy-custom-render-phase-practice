**wgsl_types > syntax**

# Module: syntax

## Contents

**Enums**

- [`AccelerationStructureTag`](#accelerationstructuretag) - Acceleration structure flags (naga extension)
- [`AccessMode`](#accessmode) - Memory access mode enumeration.
- [`AddressSpace`](#addressspace) - Address space enumeration.
- [`AssignmentOperator`](#assignmentoperator)
- [`BinaryOperator`](#binaryoperator)
- [`BuiltinValue`](#builtinvalue) - Built-in value names.
- [`ConservativeDepth`](#conservativedepth) - Naga extension: Conservative Depth.
- [`DiagnosticSeverity`](#diagnosticseverity) - Diagnostic Severity Control Names.
- [`Enumerant`](#enumerant) - One of the predeclared enumerants.
- [`InterpolationSampling`](#interpolationsampling) - Interpolation Sampling Names.
- [`InterpolationType`](#interpolationtype) -  Interpolation Type Names.
- [`SampledType`](#sampledtype)
- [`TexelFormat`](#texelformat) - Texel format enumeration.
- [`UnaryOperator`](#unaryoperator)

---

## wgsl_types::syntax::AccelerationStructureTag

*Enum*

Acceleration structure flags (naga extension)

**Variants:**
- `VertexReturn`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## wgsl_types::syntax::AccessMode

*Enum*

Memory access mode enumeration.

Reference: <https://www.w3.org/TR/WGSL/#access-mode>

**Variants:**
- `Read`
- `Write`
- `ReadWrite`
- `Atomic`

**Methods:**

- `fn is_read(self: &Self) -> bool` - Is [`Self::Read`] or [`Self::ReadWrite`]
- `fn is_write(self: &Self) -> bool` - Is [`Self::Write`] or [`Self::ReadWrite`]

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## wgsl_types::syntax::AddressSpace

*Enum*

Address space enumeration.

Reference: <https://www.w3.org/TR/WGSL/#address-spaces>

**Variants:**
- `Function`
- `Private`
- `Workgroup`
- `Uniform`
- `Storage`
- `Handle`
- `Immediate`
- `TaskPayload`
- `RayPayload` - Ray tracing pipeline payload, passed to `traceRay`.
- `IncomingRayPayload` - Ray tracing pipeline payload, received by entry points invoked by `traceRay`.

**Methods:**

- `fn default_access_mode(self: &Self) -> AccessMode`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## wgsl_types::syntax::AssignmentOperator

*Enum*

**Variants:**
- `Equal` - `=`
- `PlusEqual` - `+=`
- `MinusEqual` - `-=`
- `TimesEqual` - `*=`
- `DivisionEqual` - `/=`
- `ModuloEqual` - `%=`
- `AndEqual` - `&=`
- `OrEqual` - `|=`
- `XorEqual` - `^=`
- `ShiftRightAssign` - `>>=`
- `ShiftLeftAssign` - `<<=`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wgsl_types::syntax::BinaryOperator

*Enum*

**Variants:**
- `ShortCircuitOr` - `||`
- `ShortCircuitAnd` - `&&`
- `Addition` - `+`
- `Subtraction` - `-`
- `Multiplication` - `*`
- `Division` - `/`
- `Remainder` - `%`
- `Equality` - `==`
- `Inequality` - `!=`
- `LessThan` - `<`
- `LessThanEqual` - `<=`
- `GreaterThan` - `>`
- `GreaterThanEqual` - `>=`
- `BitwiseOr` - `|`
- `BitwiseAnd` - `&`
- `BitwiseXor` - `^`
- `ShiftLeft` - `<<`
- `ShiftRight` - `>>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wgsl_types::syntax::BuiltinValue

*Enum*

Built-in value names.

Context-dependent tokens.

Reference: <https://www.w3.org/TR/WGSL/#builtin-value-names>

**Variants:**
- `VertexIndex`
- `InstanceIndex`
- `ClipDistances`
- `Position`
- `FrontFacing`
- `FragDepth`
- `PrimitiveIndex`
- `SampleIndex`
- `SampleMask`
- `LocalInvocationId`
- `LocalInvocationIndex`
- `GlobalInvocationId`
- `GlobalInvocationIndex`
- `WorkgroupId`
- `WorkgroupIndex`
- `NumWorkgroups`
- `SubgroupInvocationId`
- `SubgroupSize`
- `SubgroupId`
- `NumSubgroups`
- `ViewIndex`
- `DrawIndex`
- `Barycentric`
- `BarycentricNoPerspective`
- `CullPrimitive`
- `PointIndex`
- `LineIndices`
- `TriangleIndices`
- `MeshTaskSize`
- `VertexCount`
- `Vertices`
- `PrimitiveCount`
- `Primitives`
- `RayInvocationId` - `vec3<u32>`, available in all ray tracing stages.
- `NumRayInvocations` - `vec3<u32>`, available in all ray tracing stages.
- `InstanceCustomData` - `u32`, available in the `any_hit` and `closest_hit` stages.
- `GeometryIndex` - `u32`, available in the `any_hit` and `closest_hit` stages.
- `WorldRayOrigin` - `vec3<f32>`, available in the `any_hit`, `closest_hit` and `miss` stages.
- `WorldRayDirection` - `vec3<f32>`, available in the `any_hit`, `closest_hit` and `miss` stages.
- `ObjectRayOrigin` - `vec3<f32>`, available in the `any_hit` and `closest_hit` stages.
- `ObjectRayDirection` - `vec3<f32>`, available in the `any_hit` and `closest_hit` stages.
- `RayTMin` - `f32`, available in the `any_hit`, `closest_hit` and `miss` stages.
- `RayTCurrentMax` - `f32`, available in the `any_hit`, `closest_hit` and `miss` stages.
- `ObjectToWorld` - `mat4x3<f32>`, available in the `any_hit` and `closest_hit` stages.
- `WorldToObject` - `mat4x3<f32>`, available in the `any_hit` and `closest_hit` stages.
- `HitKind` - `u32`, available in the `any_hit` and `closest_hit` stages.
- `HitBarycentrics`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## wgsl_types::syntax::ConservativeDepth

*Enum*

Naga extension: Conservative Depth.

**Variants:**
- `GreaterEqual`
- `LessEqual`
- `Unchanged`

**Traits:** Eq, Copy

**Trait Implementations:**

- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wgsl_types::syntax::DiagnosticSeverity

*Enum*

Diagnostic Severity Control Names.

Context-dependent tokens.

Reference: <https://www.w3.org/TR/WGSL/#diagnostic-severity-control-names>

**Variants:**
- `Error`
- `Warning`
- `Info`
- `Off`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## wgsl_types::syntax::Enumerant

*Enum*

One of the predeclared enumerants.

Reference: <https://www.w3.org/TR/WGSL/#predeclared-enumerants>

**Variants:**
- `AccessMode(AccessMode)`
- `AddressSpace(AddressSpace)`
- `TexelFormat(TexelFormat)`
- `AccelerationStructureTag(AccelerationStructureTag)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgsl_types::syntax::InterpolationSampling

*Enum*

Interpolation Sampling Names.

Context-dependent tokens.

Reference: <https://www.w3.org/TR/WGSL/#interpolation-sampling-names>

**Variants:**
- `Center`
- `Centroid`
- `Sample`
- `First`
- `Either`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## wgsl_types::syntax::InterpolationType

*Enum*

 Interpolation Type Names.

Context-dependent tokens.

Reference: <https://www.w3.org/TR/WGSL/#interpolation-type-names>

**Variants:**
- `Perspective`
- `Linear`
- `Flat`

**Traits:** Copy, Eq

**Trait Implementations:**

- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wgsl_types::syntax::SampledType

*Enum*

**Variants:**
- `I32`
- `U32`
- `F32`
- `U64` - r64uint

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(value: &Type) -> Result<Self, <Self as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## wgsl_types::syntax::TexelFormat

*Enum*

Texel format enumeration.

Reference: <https://www.w3.org/TR/WGSL/#texel-format>

**Variants:**
- `Rgba8Unorm`
- `Rgba8Snorm`
- `Rgba8Uint`
- `Rgba8Sint`
- `Rgba16Uint`
- `Rgba16Sint`
- `Rgba16Float`
- `R32Uint`
- `R32Sint`
- `R32Float`
- `Rg32Uint`
- `Rg32Sint`
- `Rg32Float`
- `Rgba32Uint`
- `Rgba32Sint`
- `Rgba32Float`
- `Bgra8Unorm`
- `R8Unorm`
- `R8Snorm`
- `R8Uint`
- `R8Sint`
- `R16Unorm`
- `R16Snorm`
- `R16Uint`
- `R16Sint`
- `R16Float`
- `Rg8Unorm`
- `Rg8Snorm`
- `Rg8Uint`
- `Rg8Sint`
- `Rg16Unorm`
- `Rg16Snorm`
- `Rg16Uint`
- `Rg16Sint`
- `Rg16Float`
- `Rgb10a2Uint`
- `Rgb10a2Unorm`
- `Rg11b10Ufloat`
- `R64Uint`
- `Rgba16Unorm`
- `Rgba16Snorm`

**Methods:**

- `fn channel_type(self: &Self) -> SampledType`
- `fn num_channels(self: &Self) -> u32`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_types::syntax::UnaryOperator

*Enum*

**Variants:**
- `LogicalNegation` - `!`
- `Negation` - `-`
- `BitwiseComplement` - `~`
- `AddressOf` - `&`
- `Indirection` - `*`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



