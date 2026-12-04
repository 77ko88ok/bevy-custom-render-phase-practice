**naga > back > hlsl**

# Module: back::hlsl

## Contents

**Structs**

- [`BindTarget`](#bindtarget) - Direct3D 12 binding information for a global variable.
- [`ExternalTextureBindTarget`](#externaltexturebindtarget) - HLSL binding information for a Naga [`External`] image global variable.
- [`FragmentEntryPoint`](#fragmententrypoint) - A fragment entry point to be considered when generating HLSL for the output interface of vertex
- [`OffsetsBindTarget`](#offsetsbindtarget) - BindTarget for dynamic storage buffer offsets
- [`Options`](#options) - Configuration used in the [`Writer`].
- [`PipelineOptions`](#pipelineoptions) - A subset of options that are meant to be changed per pipeline.
- [`ReflectionInfo`](#reflectioninfo) - Reflection info for entry point names.
- [`SamplerHeapBindTargets`](#samplerheapbindtargets)
- [`SamplerIndexBufferKey`](#samplerindexbufferkey)
- [`Writer`](#writer)

**Enums**

- [`EntryPointError`](#entrypointerror)
- [`Error`](#error)
- [`ShaderModel`](#shadermodel) - A HLSL shader model version.

**Functions**

- [`shader_stage_to_hlsl_str`](#shader_stage_to_hlsl_str)
- [`supported_capabilities`](#supported_capabilities)

**Type Aliases**

- [`BindingMap`](#bindingmap)
- [`DynamicStorageBufferOffsetsTargets`](#dynamicstoragebufferoffsetstargets)
- [`ExternalTextureBindingMap`](#externaltexturebindingmap)
- [`SamplerIndexBufferBindingMap`](#samplerindexbufferbindingmap)

---

## naga::back::hlsl::BindTarget

*Struct*

Direct3D 12 binding information for a global variable.

This type provides the HLSL-specific information Naga needs to declare and
access an HLSL global variable that cannot be derived from the `Module`
itself.

An HLSL global variable declaration includes details that the Direct3D API
will use to refer to it. For example:

   RWByteAddressBuffer s_sasm : register(u0, space2);

This defines a global `s_sasm` that a Direct3D root signature would refer to
as register `0` in register space `2` in a `UAV` descriptor range. Naga can
infer the register's descriptor range type from the variable's address class
(writable [`Storage`] variables are implemented by Direct3D Unordered Access
Views, the `u` register type), but the register number and register space
must be supplied by the user.

The [`back::hlsl::Options`] structure provides `BindTarget`s for various
situations in which Naga may need to generate an HLSL global variable, like
[`binding_map`] for Naga global variables, or [`immediates_target`] for
a module's sole [`Immediate`] variable. See those fields' documentation
for details.

[`Storage`]: crate::ir::AddressSpace::Storage
[`back::hlsl::Options`]: Options
[`binding_map`]: Options::binding_map
[`immediates_target`]: Options::immediates_target
[`Immediate`]: crate::ir::AddressSpace::Immediate

**Fields:**
- `space: u8`
- `register: u32` - For regular bindings this is the register number.
- `binding_array_size: Option<u32>` - If the binding is an unsized binding array, this overrides the size.
- `dynamic_storage_buffer_offsets_index: Option<u32>` - This is the index in the buffer at [`Options::dynamic_storage_buffer_offsets_targets`].
- `restrict_indexing: bool` - This is a hint that we need to restrict indexing of vectors, matrices and arrays.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## naga::back::hlsl::BindingMap

*Type Alias*: `alloc::collections::BTreeMap<crate::ResourceBinding, BindTarget>`



## naga::back::hlsl::DynamicStorageBufferOffsetsTargets

*Type Alias*: `alloc::collections::BTreeMap<u32, OffsetsBindTarget>`



## naga::back::hlsl::EntryPointError

*Enum*

**Variants:**
- `MissingBinding(crate::ResourceBinding)`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga::back::hlsl::Error

*Enum*

**Variants:**
- `IoError(core::fmt::Error)`
- `UnsupportedScalar(crate::Scalar)`
- `Unimplemented(alloc::string::String)`
- `Custom(alloc::string::String)`
- `Override`
- `ResolveArraySizeError(proc::ResolveArraySizeError)`
- `EntryPointNotFound(ir::ShaderStage, alloc::string::String)`
- `ShaderModelTooLow(alloc::string::String, ShaderModel)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: proc::ResolveArraySizeError) -> Self`
- **From**
  - `fn from(source: FmtError) -> Self`



## naga::back::hlsl::ExternalTextureBindTarget

*Struct*

HLSL binding information for a Naga [`External`] image global variable.

See the module documentation's section on [External textures][mod] for details.

[`External`]: crate::ir::ImageClass::External
[mod]: #external-textures

**Fields:**
- `planes: [BindTarget; 3]` - HLSL binding information for the individual plane textures.
- `params: BindTarget` - HLSL binding information for a buffer holding the sampling parameters.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::back::hlsl::ExternalTextureBindingMap

*Type Alias*: `alloc::collections::BTreeMap<crate::ResourceBinding, ExternalTextureBindTarget>`



## naga::back::hlsl::FragmentEntryPoint

*Struct*

A fragment entry point to be considered when generating HLSL for the output interface of vertex
entry points.

This is provided as an optional parameter to [`Writer::write`].

If this is provided, vertex outputs will be removed if they are not inputs of this fragment
entry point. This is necessary for generating correct HLSL when some of the vertex shader
outputs are not consumed by the fragment shader.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(module: &'a crate::Module, ep_name: &'a str) -> Option<Self>` - Returns `None` if the entry point with the provided name can't be found or isn't a fragment

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::back::hlsl::OffsetsBindTarget

*Struct*

BindTarget for dynamic storage buffer offsets

**Fields:**
- `space: u8`
- `register: u32`
- `size: u32`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::back::hlsl::Options

*Struct*

Configuration used in the [`Writer`].

**Fields:**
- `shader_model: ShaderModel` - The hlsl shader model to be used
- `binding_map: BindingMap` - HLSL binding information for each Naga global variable.
- `fake_missing_bindings: bool` - Don't panic on missing bindings, instead generate any HLSL.
- `special_constants_binding: Option<BindTarget>` - Add special constants to `SV_VertexIndex` and `SV_InstanceIndex`,
- `immediates_target: Option<BindTarget>` - HLSL binding information for the [`Immediate`] global, if present.
- `sampler_heap_target: SamplerHeapBindTargets` - HLSL binding information for the sampler heap and comparison sampler heap.
- `sampler_buffer_binding_map: SamplerIndexBufferBindingMap` - Mapping of each bind group's sampler index buffer to a bind target.
- `dynamic_storage_buffer_offsets_targets: DynamicStorageBufferOffsetsTargets` - Bind target for dynamic storage buffer offsets
- `external_texture_binding_map: ExternalTextureBindingMap` - HLSL binding information for [`External`] image global variables.
- `zero_initialize_workgroup_memory: bool` - Should workgroup variables be zero initialized (by polyfilling)?
- `restrict_indexing: bool` - Should we restrict indexing of vectors, matrices and arrays?
- `force_loop_bounding: bool` - If set, loops will have code injected into them, forcing the compiler
- `task_dispatch_limits: Option<crate::TaskDispatchLimits>` - Limits to the mesh shader dispatch group a task workgroup can dispatch.
- `mesh_shader_primitive_indices_clamp: bool` - If true, naga may generate checks that the primitive indices are valid in the output.
- `ray_query_initialization_tracking: bool` - if set, ray queries will get a variable to track their state to prevent

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::back::hlsl::PipelineOptions

*Struct*

A subset of options that are meant to be changed per pipeline.

**Fields:**
- `entry_point: Option<(ir::ShaderStage, alloc::string::String)>` - The entry point to write.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::back::hlsl::ReflectionInfo

*Struct*

Reflection info for entry point names.

**Fields:**
- `entry_point_names: alloc::vec::Vec<Result<alloc::string::String, EntryPointError>>` - Mapping of the entry point names.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## naga::back::hlsl::SamplerHeapBindTargets

*Struct*

**Fields:**
- `standard_samplers: BindTarget`
- `comparison_samplers: BindTarget`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## naga::back::hlsl::SamplerIndexBufferBindingMap

*Type Alias*: `alloc::collections::BTreeMap<SamplerIndexBufferKey, BindTarget>`



## naga::back::hlsl::SamplerIndexBufferKey

*Struct*

**Fields:**
- `group: u32`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## naga::back::hlsl::ShaderModel

*Enum*

A HLSL shader model version.

**Variants:**
- `V5_0`
- `V5_1`
- `V6_0`
- `V6_1`
- `V6_2`
- `V6_3`
- `V6_4`
- `V6_5`
- `V6_6`
- `V6_7`
- `V6_8`
- `V6_9`

**Methods:**

- `fn to_str(self: Self) -> &'static str`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::back::hlsl::Writer

*Struct*

**Generic Parameters:**
- 'a
- W

**Methods:**

- `fn new(out: W, options: &'a Options, pipeline_options: &'a PipelineOptions) -> Self`
- `fn write(self: & mut Self, module: &Module, module_info: &valid::ModuleInfo, fragment_entry_point: Option<&FragmentEntryPoint>) -> Result<super::ReflectionInfo, Error>`



## naga::back::hlsl::shader_stage_to_hlsl_str

*Function*

```rust
fn shader_stage_to_hlsl_str(st: nt::ShaderStage) -> &'static str
```



## naga::back::hlsl::supported_capabilities

*Function*

```rust
fn supported_capabilities() -> crate::valid::Capabilities
```



