**naga > valid > interface**

# Module: valid::interface

## Contents

**Enums**

- [`EntryPointError`](#entrypointerror)
- [`GlobalVariableError`](#globalvariableerror)
- [`VaryingError`](#varyingerror)

---

## naga::valid::interface::EntryPointError

*Enum*

**Variants:**
- `Conflict`
- `MissingVertexOutputPosition`
- `UnexpectedEarlyDepthTest`
- `UnexpectedWorkgroupSize`
- `OutOfRangeWorkgroupSize`
- `ForbiddenStageOperations`
- `InvalidGlobalUsage(crate::arena::Handle<crate::GlobalVariable>, super::GlobalUse)`
- `MoreThanOneImmediateUsed`
- `BindingCollision(crate::arena::Handle<crate::GlobalVariable>)`
- `Argument(u32, VaryingError)`
- `Result(VaryingError)`
- `Function(super::FunctionError)`
- `UnsupportedCapability(super::Capabilities)`
- `ExpectedMeshShaderAttributes`
- `UnexpectedMeshShaderAttributes`
- `UnexpectedTaskPayload`
- `TaskPayloadWrongAddressSpace`
- `WrongTaskPayloadUsed`
- `WrongTaskShaderEntryResult`
- `ExpectedTaskPayload`
- `BadMeshOutputVariableType`
- `BadMeshOutputVariableField`
- `UnexpectedMeshShaderEntryResult`
- `InvalidMeshOutputType`
- `InvalidMeshPrimitiveOutputType`
- `WrongMeshOutputAddressSpace`
- `TaskPayloadTooSmall(u32)`
- `RayPayloadInInvalidStage(crate::ShaderStage)`
- `IncomingRayPayloadInInvalidStage(crate::ShaderStage)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: VaryingError) -> Self`
- **From**
  - `fn from(source: FunctionError) -> Self`



## naga::valid::interface::GlobalVariableError

*Enum*

**Variants:**
- `InvalidUsage(crate::AddressSpace)`
- `InvalidType(crate::AddressSpace)`
- `InvalidBindingArray(crate::arena::Handle<crate::Type>)`
- `MissingTypeFlags{ required: super::TypeFlags, seen: super::TypeFlags }`
- `UnsupportedCapability(super::Capabilities)`
- `InvalidBinding`
- `Alignment(crate::AddressSpace, crate::arena::Handle<crate::Type>, super::Disalignment)`
- `InitializerExprType`
- `InitializerType`
- `InitializerNotAllowed(crate::AddressSpace)`
- `StorageAddressSpaceWriteOnlyNotSupported`
- `InvalidImmediateType(super::ImmediateError)`
- `ZeroSizedTaskPayload`
- `InvalidMemoryDecorationsAddressSpace`
- `CoherentNotSupported`
- `VolatileNotSupported`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## naga::valid::interface::VaryingError

*Enum*

**Variants:**
- `InvalidType(crate::arena::Handle<crate::Type>)`
- `NotIOShareableType(crate::arena::Handle<crate::Type>)`
- `InvalidInterpolationInStage(crate::Interpolation, crate::ShaderStage)`
- `InvalidInterpolationSamplingCombination{ interpolation: crate::Interpolation, sampling: crate::Sampling }`
- `InvalidInterpolationForInteger`
- `MissingInterpolation`
- `InvalidBuiltInStage(crate::BuiltIn)`
- `InvalidBuiltInType(crate::BuiltIn, crate::TypeInner)`
- `MissingBinding`
- `MemberMissingBinding(u32)`
- `BindingCollision{ location: u32 }`
- `BindingCollisionBlendSrc{ blend_src: u32 }`
- `DuplicateBuiltIn(crate::BuiltIn)`
- `UnsupportedCapability(super::Capabilities)`
- `InvalidInputAttributeInStage(&'static str, crate::ShaderStage)`
- `InvalidAttributeInStage(&'static str, crate::ShaderStage)`
- `InvalidBlendSrcIndex{ location: u32, blend_src: u32 }`
- `IncompleteBlendSrcUsage{ present_blend_src: u32 }`
- `InvalidBlendSrcWithOtherBindings{ location: u32 }`
- `BlendSrcOutputTypeMismatch{ blend_src_0_type: crate::arena::Handle<crate::Type>, blend_src_1_type: crate::arena::Handle<crate::Type> }`
- `BlendSrcNotOnStructMember`
- `InvalidMultiDimensionalSubgroupBuiltIn`
- `InvalidPerPrimitive`
- `MissingPerPrimitive`
- `PerVertexNotArrayOfThree`
- `InvalidPerVertexSampling`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



