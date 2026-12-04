**wgpu_types > render**

# Module: render

## Contents

**Structs**

- [`BlendComponent`](#blendcomponent) - Describes a blend component of a [`BlendState`].
- [`BlendState`](#blendstate) - Describe the blend state of a render pipeline,
- [`ColorTargetState`](#colortargetstate) - Describes the color state of a render pipeline.
- [`ColorWrites`](#colorwrites) - Color write mask. Disabled color channels will not be written to.
- [`DepthBiasState`](#depthbiasstate) - Describes the biasing setting for the depth target.
- [`DepthStencilState`](#depthstencilstate) - Describes the depth/stencil state in a render pipeline.
- [`DispatchIndirectArgs`](#dispatchindirectargs) - Argument buffer layout for `dispatch_workgroups_indirect` commands.
- [`DrawIndexedIndirectArgs`](#drawindexedindirectargs) - Argument buffer layout for `draw_indexed_indirect` commands.
- [`DrawIndirectArgs`](#drawindirectargs) - Argument buffer layout for `draw_indirect` commands.
- [`MultisampleState`](#multisamplestate) - Describes the multi-sampling state of a render pipeline.
- [`Operations`](#operations) - Pair of load and store operations for an attachment aspect.
- [`PrimitiveState`](#primitivestate) - Describes the state of primitive assembly and rasterization in a render pipeline.
- [`RenderBundleDepthStencil`](#renderbundledepthstencil) - Describes the depth/stencil attachment for render bundles.
- [`RenderBundleDescriptor`](#renderbundledescriptor) - Describes a [`RenderBundle`](../wgpu/struct.RenderBundle.html).
- [`StencilFaceState`](#stencilfacestate) - Describes stencil state in a render pipeline.
- [`StencilState`](#stencilstate) - State of the stencil operation (fixed-pipeline stage).

**Enums**

- [`BlendFactor`](#blendfactor) - Alpha blend factor.
- [`BlendOperation`](#blendoperation) - Alpha blend operation.
- [`CompareFunction`](#comparefunction) - Comparison function used for depth and stencil operations.
- [`Face`](#face) - Face of a vertex.
- [`FrontFace`](#frontface) - Vertex winding order which classifies the "front" face of a triangle.
- [`IndexFormat`](#indexformat) - Format of indices used with pipeline.
- [`LoadOp`](#loadop) - Operation to perform to the output attachment at the start of a render pass.
- [`PolygonMode`](#polygonmode) - Type of drawing mode for polygons
- [`PrimitiveTopology`](#primitivetopology) - Primitive type the input mesh is composed of.
- [`StencilOperation`](#stenciloperation) - Operation to perform on the stencil value.
- [`StoreOp`](#storeop) - Operation to perform to the output attachment at the end of a render pass.

---

## wgpu_types::render::BlendComponent

*Struct*

Describes a blend component of a [`BlendState`].

Corresponds to [WebGPU `GPUBlendComponent`](
https://gpuweb.github.io/gpuweb/#dictdef-gpublendcomponent).

**Fields:**
- `src_factor: BlendFactor` - Multiplier for the source, which is produced by the fragment shader.
- `dst_factor: BlendFactor` - Multiplier for the destination, which is stored in the target.
- `operation: BlendOperation` - The binary operation applied to the source and destination,

**Methods:**

- `fn uses_constant(self: &Self) -> bool` - Returns true if the state relies on the constant color, which is

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::render::BlendFactor

*Enum*

Alpha blend factor.

Corresponds to [WebGPU `GPUBlendFactor`](
https://gpuweb.github.io/gpuweb/#enumdef-gpublendfactor). Values using `Src1`
require [`Features::DUAL_SOURCE_BLENDING`] and can only be used with the first
render target.

For further details on how the blend factors are applied, see the analogous
functionality in OpenGL: <https://www.khronos.org/opengl/wiki/Blending#Blending_Parameters>.

**Variants:**
- `Zero` - 0.0
- `One` - 1.0
- `Src` - S.component
- `OneMinusSrc` - 1.0 - S.component
- `SrcAlpha` - S.alpha
- `OneMinusSrcAlpha` - 1.0 - S.alpha
- `Dst` - D.component
- `OneMinusDst` - 1.0 - D.component
- `DstAlpha` - D.alpha
- `OneMinusDstAlpha` - 1.0 - D.alpha
- `SrcAlphaSaturated` - min(S.alpha, 1.0 - D.alpha)
- `Constant` - Constant
- `OneMinusConstant` - 1.0 - Constant
- `Src1` - S1.component
- `OneMinusSrc1` - 1.0 - S1.component
- `Src1Alpha` - S1.alpha
- `OneMinusSrc1Alpha` - 1.0 - S1.alpha

**Methods:**

- `fn ref_second_blend_source(self: &Self) -> bool` - Returns `true` if the blend factor references the second blend source.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::render::BlendOperation

*Enum*

Alpha blend operation.

Corresponds to [WebGPU `GPUBlendOperation`](
https://gpuweb.github.io/gpuweb/#enumdef-gpublendoperation).

For further details on how the blend operations are applied, see
the analogous functionality in OpenGL: <https://www.khronos.org/opengl/wiki/Blending#Blend_Equations>.

**Variants:**
- `Add` - Src + Dst
- `Subtract` - Src - Dst
- `ReverseSubtract` - Dst - Src
- `Min` - min(Src, Dst)
- `Max` - max(Src, Dst)

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::render::BlendState

*Struct*

Describe the blend state of a render pipeline,
within [`ColorTargetState`].

Corresponds to [WebGPU `GPUBlendState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpublendstate).

**Fields:**
- `color: BlendComponent` - Color equation.
- `alpha: BlendComponent` - Alpha equation.

**Methods:**


**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::render::ColorTargetState

*Struct*

Describes the color state of a render pipeline.

Corresponds to [WebGPU `GPUColorTargetState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpucolortargetstate).

**Fields:**
- `format: crate::TextureFormat` - The [`TextureFormat`] of the image that this pipeline will render to. Must match the format
- `blend: Option<BlendState>` - The blending that is used for this pipeline.
- `write_mask: ColorWrites` - Mask which enables/disables writes to different color/alpha channel.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **From**
  - `fn from(format: crate::TextureFormat) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::render::ColorWrites

*Struct*

Color write mask. Disabled color channels will not be written to.

Corresponds to [WebGPU `GPUColorWriteFlags`](
https://gpuweb.github.io/gpuweb/#typedefdef-gpucolorwriteflags).

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<ColorWrites>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<ColorWrites>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: ColorWrites) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> ColorWrites`
  - `fn all_named() -> ColorWrites`



## wgpu_types::render::CompareFunction

*Enum*

Comparison function used for depth and stencil operations.

Corresponds to [WebGPU `GPUCompareFunction`](
https://gpuweb.github.io/gpuweb/#enumdef-gpucomparefunction).

**Variants:**
- `Never` - Function never passes
- `Less` - Function passes if new value less than existing value
- `Equal` - Function passes if new value is equal to existing value. When using
- `LessEqual` - Function passes if new value is less than or equal to existing value
- `Greater` - Function passes if new value is greater than existing value
- `NotEqual` - Function passes if new value is not equal to existing value. When using
- `GreaterEqual` - Function passes if new value is greater than or equal to existing value
- `Always` - Function always passes

**Methods:**

- `fn needs_ref_value(self: Self) -> bool` - Returns true if the comparison depends on the reference value.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`



## wgpu_types::render::DepthBiasState

*Struct*

Describes the biasing setting for the depth target.

For use in [`DepthStencilState`].

Corresponds to a portion of [WebGPU `GPUDepthStencilState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpudepthstencilstate).

**Fields:**
- `constant: i32` - Constant depth biasing factor, in basic units of the depth format.
- `slope_scale: f32` - Slope depth biasing factor.
- `clamp: f32` - Depth bias clamp value (absolute).

**Methods:**

- `fn is_enabled(self: &Self) -> bool` - Returns true if the depth biasing is enabled.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## wgpu_types::render::DepthStencilState

*Struct*

Describes the depth/stencil state in a render pipeline.

Corresponds to [WebGPU `GPUDepthStencilState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpudepthstencilstate).

**Fields:**
- `format: crate::TextureFormat` - Format of the depth/stencil buffer, must be special depth format. Must match the format
- `depth_write_enabled: Option<bool>` - Whether to write updated depth values to the depth attachment.
- `depth_compare: Option<CompareFunction>` - Comparison function used to compare depth values in the depth test.
- `stencil: StencilState` - Stencil state.
- `bias: DepthBiasState` - Depth bias state.

**Methods:**

- `fn stencil(format: crate::TextureFormat, stencil: StencilState) -> DepthStencilState` - Construct `DepthStencilState` for a stencil operation with no depth operation.
- `fn is_depth_enabled(self: &Self) -> bool` - Returns true if the depth testing is enabled.
- `fn is_depth_read_only(self: &Self) -> bool` - Returns true if the state doesn't mutate the depth buffer.
- `fn is_stencil_read_only(self: &Self, cull_mode: Option<Face>) -> bool` - Returns true if the state doesn't mutate the stencil.
- `fn is_read_only(self: &Self, cull_mode: Option<Face>) -> bool` - Returns true if the state doesn't mutate either depth or stencil of the target.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::render::DispatchIndirectArgs

*Struct*

Argument buffer layout for `dispatch_workgroups_indirect` commands.

**Fields:**
- `x: u32` - The number of work groups in X dimension.
- `y: u32` - The number of work groups in Y dimension.
- `z: u32` - The number of work groups in Z dimension.

**Methods:**

- `fn as_bytes(self: &Self) -> &[u8]` - Returns the bytes representation of the struct, ready to be written into a buffer.

**Traits:** Copy, Pod, Zeroable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::render::DrawIndexedIndirectArgs

*Struct*

Argument buffer layout for `draw_indexed_indirect` commands.

**Fields:**
- `index_count: u32` - The number of indices to draw.
- `instance_count: u32` - The number of instances to draw.
- `first_index: u32` - The first index within the index buffer.
- `base_vertex: i32` - The value added to the vertex index before indexing into the vertex buffer.
- `first_instance: u32` - The instance ID of the first instance to draw.

**Methods:**

- `fn as_bytes(self: &Self) -> &[u8]` - Returns the bytes representation of the struct, ready to be written in a buffer.

**Traits:** Pod, Zeroable, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_types::render::DrawIndirectArgs

*Struct*

Argument buffer layout for `draw_indirect` commands.

**Fields:**
- `vertex_count: u32` - The number of vertices to draw.
- `instance_count: u32` - The number of instances to draw.
- `first_vertex: u32` - The Index of the first vertex to draw.
- `first_instance: u32` - The instance ID of the first instance to draw.

**Methods:**

- `fn as_bytes(self: &Self) -> &[u8]` - Returns the bytes representation of the struct, ready to be written in a buffer.

**Traits:** Zeroable, Copy, Pod

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::render::Face

*Enum*

Face of a vertex.

Corresponds to [WebGPU `GPUCullMode`](
https://gpuweb.github.io/gpuweb/#enumdef-gpucullmode),
except that the `"none"` value is represented using `Option<Face>` instead.

**Variants:**
- `Front` - Front face
- `Back` - Back face

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::render::FrontFace

*Enum*

Vertex winding order which classifies the "front" face of a triangle.

Corresponds to [WebGPU `GPUFrontFace`](
https://gpuweb.github.io/gpuweb/#enumdef-gpufrontface).

**Variants:**
- `Ccw` - Triangles with vertices in counter clockwise order are considered the front face.
- `Cw` - Triangles with vertices in clockwise order are considered the front face.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::render::IndexFormat

*Enum*

Format of indices used with pipeline.

Corresponds to [WebGPU `GPUIndexFormat`](
https://gpuweb.github.io/gpuweb/#enumdef-gpuindexformat).

**Variants:**
- `Uint16` - Indices are 16 bit unsigned integers.
- `Uint32` - Indices are 32 bit unsigned integers.

**Methods:**

- `fn byte_size(self: &Self) -> u32` - Returns the size in bytes of the index format

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`



## wgpu_types::render::LoadOp

*Enum*

Operation to perform to the output attachment at the start of a render pass.

Corresponds to [WebGPU `GPULoadOp`](https://gpuweb.github.io/gpuweb/#enumdef-gpuloadop),
plus the corresponding clearValue.

**Generic Parameters:**
- V

**Variants:**
- `Clear(V)` - Loads the specified value for this attachment into the render pass.
- `Load` - Loads the existing value for this attachment into the render pass.
- `DontCare(crate::LoadOpDontCare)` - The render target has undefined contents at the start of the render pass.

**Methods:**

- `fn eq_variant<T>(self: &Self, other: LoadOp<T>) -> bool` - Returns true if variants are same (ignoring clear value)

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::render::MultisampleState

*Struct*

Describes the multi-sampling state of a render pipeline.

Corresponds to [WebGPU `GPUMultisampleState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpumultisamplestate).

**Fields:**
- `count: u32` - The number of samples calculated per pixel (for MSAA). For non-multisampled textures,
- `mask: u64` - Bitmask that restricts the samples of a pixel modified by this pipeline. All samples
- `alpha_to_coverage_enabled: bool` - When enabled, produces another sample mask per pixel based on the alpha output value, that

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::render::Operations

*Struct*

Pair of load and store operations for an attachment aspect.

This type is unique to the Rust API of `wgpu`. In the WebGPU specification,
separate `loadOp` and `storeOp` fields are used instead.

**Generic Parameters:**
- V

**Fields:**
- `load: LoadOp<V>` - How data should be read through this attachment.
- `store: StoreOp` - Whether data will be written to through this attachment.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::render::PolygonMode

*Enum*

Type of drawing mode for polygons

**Variants:**
- `Fill` - Polygons are filled
- `Line` - Polygons are drawn as line segments
- `Point` - Polygons are drawn as points

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::render::PrimitiveState

*Struct*

Describes the state of primitive assembly and rasterization in a render pipeline.

Corresponds to [WebGPU `GPUPrimitiveState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuprimitivestate).

**Fields:**
- `topology: PrimitiveTopology` - The primitive topology used to interpret vertices.
- `strip_index_format: Option<IndexFormat>` - When drawing strip topologies with indices, this is the required format for the index buffer.
- `front_face: FrontFace` - The face to consider the front for the purpose of culling and stencil operations.
- `cull_mode: Option<Face>` - The face culling mode.
- `unclipped_depth: bool` - If set to true, the polygon depth is not clipped to 0-1 before rasterization.
- `polygon_mode: PolygonMode` - Controls the way each polygon is rasterized. Can be either `Fill` (default), `Line` or `Point`
- `conservative: bool` - If set to true, the primitives are rendered with conservative overestimation. I.e. any rastered pixel touched by it is filled.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::render::PrimitiveTopology

*Enum*

Primitive type the input mesh is composed of.

Corresponds to [WebGPU `GPUPrimitiveTopology`](
https://gpuweb.github.io/gpuweb/#enumdef-gpuprimitivetopology).

**Variants:**
- `PointList` - Vertex data is a list of points. Each vertex is a new point.
- `LineList` - Vertex data is a list of lines. Each pair of vertices composes a new line.
- `LineStrip` - Vertex data is a strip of lines. Each set of two adjacent vertices form a line.
- `TriangleList` - Vertex data is a list of triangles. Each set of 3 vertices composes a new triangle.
- `TriangleStrip` - Vertex data is a triangle strip. Each set of three adjacent vertices form a triangle.

**Methods:**

- `fn is_strip(self: &Self) -> bool` - Returns true for strip topologies.
- `fn is_triangles(self: &Self) -> bool` - Returns true for triangle topologies.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wgpu_types::render::RenderBundleDepthStencil

*Struct*

Describes the depth/stencil attachment for render bundles.

Corresponds to a portion of [WebGPU `GPURenderBundleEncoderDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurenderbundleencoderdescriptor).

**Fields:**
- `format: crate::TextureFormat` - Format of the attachment.
- `depth_read_only: bool` - If the depth aspect of the depth stencil attachment is going to be written to.
- `stencil_read_only: bool` - If the stencil aspect of the depth stencil attachment is going to be written to.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::render::RenderBundleDescriptor

*Struct*

Describes a [`RenderBundle`](../wgpu/struct.RenderBundle.html).

Corresponds to [WebGPU `GPURenderBundleDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurenderbundledescriptor).

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Debug label of the render bundle encoder. This will show up in graphics debuggers for easy identification.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> RenderBundleDescriptor<K>` - Takes a closure and maps the label of the render bundle descriptor into another.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::render::StencilFaceState

*Struct*

Describes stencil state in a render pipeline.

If you are not using stencil state, set this to [`StencilFaceState::IGNORE`].

Corresponds to [WebGPU `GPUStencilFaceState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpustencilfacestate).

**Fields:**
- `compare: CompareFunction` - Comparison function that determines if the fail_op or pass_op is used on the stencil buffer.
- `fail_op: StencilOperation` - Operation that is performed when stencil test fails.
- `depth_fail_op: StencilOperation` - Operation that is performed when depth test fails but stencil test succeeds.
- `pass_op: StencilOperation` - Operation that is performed when stencil test success.

**Methods:**

- `fn needs_ref_value(self: &Self) -> bool` - Returns true if the face state uses the reference value for testing or operation.
- `fn is_read_only(self: &Self) -> bool` - Returns true if the face state doesn't mutate the target values.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::render::StencilOperation

*Enum*

Operation to perform on the stencil value.

Corresponds to [WebGPU `GPUStencilOperation`](
https://gpuweb.github.io/gpuweb/#enumdef-gpustenciloperation).

**Variants:**
- `Keep` - Keep stencil value unchanged.
- `Zero` - Set stencil value to zero.
- `Replace` - Replace stencil value with value provided in most recent call to
- `Invert` - Bitwise inverts stencil value.
- `IncrementClamp` - Increments stencil value by one, clamping on overflow.
- `DecrementClamp` - Decrements stencil value by one, clamping on underflow.
- `IncrementWrap` - Increments stencil value by one, wrapping on overflow.
- `DecrementWrap` - Decrements stencil value by one, wrapping on underflow.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::render::StencilState

*Struct*

State of the stencil operation (fixed-pipeline stage).

For use in [`DepthStencilState`].

Corresponds to a portion of [WebGPU `GPUDepthStencilState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpudepthstencilstate).

**Fields:**
- `front: StencilFaceState` - Front face mode.
- `back: StencilFaceState` - Back face mode.
- `read_mask: u32` - Stencil values are AND'd with this mask when reading and writing from the stencil buffer. Only low 8 bits are used.
- `write_mask: u32` - Stencil values are AND'd with this mask when writing to the stencil buffer. Only low 8 bits are used.

**Methods:**

- `fn is_enabled(self: &Self) -> bool` - Returns true if the stencil test is enabled.
- `fn is_read_only(self: &Self, cull_mode: Option<Face>) -> bool` - Returns true if the state doesn't mutate the target values.
- `fn needs_ref_value(self: &Self) -> bool` - Returns true if the stencil state uses the reference value for testing.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::render::StoreOp

*Enum*

Operation to perform to the output attachment at the end of a render pass.

Corresponds to [WebGPU `GPUStoreOp`](https://gpuweb.github.io/gpuweb/#enumdef-gpustoreop).

**Variants:**
- `Store` - Stores the resulting value of the render pass for this attachment.
- `Discard` - Discards the resulting value of the render pass for this attachment.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`



