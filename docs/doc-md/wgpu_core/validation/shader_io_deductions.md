**wgpu_core > validation > shader_io_deductions**

# Module: validation::shader_io_deductions

## Contents

**Enums**

- [`InterStageBuiltIn`](#interstagebuiltin) - A [`naga::BuiltIn`] that counts towards
- [`MaxFragmentShaderInputDeduction`](#maxfragmentshaderinputdeduction) - Max shader I/O variable deductions for vertex shader output. Used by
- [`MaxVertexShaderOutputDeduction`](#maxvertexshaderoutputdeduction) - Max shader I/O variable deductions for vertex shader output. Used by

---

## wgpu_core::validation::shader_io_deductions::InterStageBuiltIn

*Enum*

A [`naga::BuiltIn`] that counts towards
a [`MaxFragmentShaderInputDeduction::InterStageBuiltIn`].

See also <https://www.w3.org/TR/webgpu/#inter-stage-builtins>.

**Variants:**
- `Position`
- `FrontFacing`
- `SampleIndex`
- `SampleMask`
- `PrimitiveIndex`
- `SubgroupInvocationId`
- `SubgroupSize`
- `PointCoord`
- `Barycentric`
- `ViewIndex`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::validation::shader_io_deductions::MaxFragmentShaderInputDeduction

*Enum*

Max shader I/O variable deductions for vertex shader output. Used by
[`StageError::TooManyUserDefinedFragmentInputs`] and
[`StageError::FragmentInputLocationTooLarge`].

**Variants:**
- `InterStageBuiltIn(InterStageBuiltIn)`

**Methods:**

- `fn for_variables(self: Self) -> u32`
- `fn from_inter_stage_builtin(builtin: naga::BuiltIn) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::validation::shader_io_deductions::MaxVertexShaderOutputDeduction

*Enum*

Max shader I/O variable deductions for vertex shader output. Used by
[`StageError::TooManyUserDefinedVertexOutputs`] and
[`StageError::VertexOutputLocationTooLarge`].

**Variants:**
- `PointListPrimitiveTopology` - When a pipeline's [`crate::pipeline::RenderPipelineDescriptor::primitive`] is set to
- `ClipDistances{ array_size: u32 }` - When a clip distances array primitive is used in an output.

**Methods:**

- `fn for_variables(self: Self) -> u32`
- `fn for_location(self: Self) -> u32`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



