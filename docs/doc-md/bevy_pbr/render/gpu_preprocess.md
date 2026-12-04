**bevy_pbr > render > gpu_preprocess**

# Module: render::gpu_preprocess

## Contents

**Structs**

- [`BinUnpackingBindGroups`](#binunpackingbindgroups) - A resource, part of the render world, that stores all the bind groups for
- [`BinUnpackingPipeline`](#binunpackingpipeline) - The pipeline for the `unpack_bins` compute shader.
- [`BuildIndirectParametersBindGroups`](#buildindirectparametersbindgroups) - The bind groups for the compute shaders that reset indirect draw counts and
- [`BuildIndirectParametersPipeline`](#buildindirectparameterspipeline) - The pipeline for the indirect parameter building shader.
- [`BuildIndirectParametersPipelineKey`](#buildindirectparameterspipelinekey) - Specifies variants of the indirect parameter building shader.
- [`GpuMeshPreprocessPlugin`](#gpumeshpreprocessplugin) - A plugin that builds mesh uniforms on GPU.
- [`PhaseBuildIndirectParametersBindGroups`](#phasebuildindirectparametersbindgroups) - The per-phase set of bind groups for the compute shaders that reset indirect
- [`PreprocessBindGroups`](#preprocessbindgroups) - The compute shader bind group for the mesh preprocessing pass for each
- [`PreprocessPhasePipelines`](#preprocessphasepipelines) - Compute shader pipelines for a specific phase: early, late, or main.
- [`PreprocessPipeline`](#preprocesspipeline) - The pipeline for the GPU mesh preprocessing shader.
- [`PreprocessPipelineKey`](#preprocesspipelinekey) - Specifies variants of the mesh preprocessing shader.
- [`PreprocessPipelines`](#preprocesspipelines) - The compute shader pipelines for the GPU mesh preprocessing and indirect
- [`ResetIndirectBatchSetsPipeline`](#resetindirectbatchsetspipeline) - The pipeline for the batch set count reset shader.
- [`SkipGpuPreprocess`](#skipgpupreprocess) - Stops the `GpuPreprocessNode` attempting to generate the buffer for this view
- [`UniformAllocationBindGroups`](#uniformallocationbindgroups) - A resource, part of the render world, that stores all the bind groups for
- [`UniformAllocationFanPipeline`](#uniformallocationfanpipeline) - The pipeline for the third step of the `allocate_uniforms` shader.
- [`UniformAllocationGlobalScanPipeline`](#uniformallocationglobalscanpipeline) - The pipeline for the second step of the `allocate_uniforms` shader.
- [`UniformAllocationLocalScanPipeline`](#uniformallocationlocalscanpipeline) - The pipeline for the first step of the `allocate_uniforms` shader.
- [`UniformAllocationPipelines`](#uniformallocationpipelines) - Pipelines for the `allocate_uniforms` compute shader.
- [`ViewPhaseBinUnpackingBindGroup`](#viewphasebinunpackingbindgroup) - The bind group for the `unpack_bins` shader for a single combination of
- [`ViewPhaseBinUnpackingBindGroups`](#viewphasebinunpackingbindgroups) - The bind groups for the `unpack_bins` shader for a single (view, phase)
- [`ViewPhaseUniformAllocationBindGroup`](#viewphaseuniformallocationbindgroup) - The bind group for the `allocate_uniforms` shader for a single combination
- [`ViewPhaseUniformAllocationBindGroups`](#viewphaseuniformallocationbindgroups) - The bind groups for the `allocate_uniforms` shader for a single (view,

**Enums**

- [`PhasePreprocessBindGroups`](#phasepreprocessbindgroups) - The compute shader bind group for the mesh preprocessing step for a single

**Functions**

- [`allocate_uniforms`](#allocate_uniforms) - A rendering system that invokes a compute shader for each batch set in order
- [`early_gpu_preprocess`](#early_gpu_preprocess)
- [`early_prepass_build_indirect_parameters`](#early_prepass_build_indirect_parameters) - A render graph system, run for each view, that builds the indirect
- [`late_gpu_preprocess`](#late_gpu_preprocess)
- [`late_prepass_build_indirect_parameters`](#late_prepass_build_indirect_parameters) - A render graph system, run for each view, that builds the indirect
- [`main_build_indirect_parameters`](#main_build_indirect_parameters) - A render graph system, run for each view, that builds the indirect
- [`prepare_preprocess_bind_groups`](#prepare_preprocess_bind_groups) - A system that attaches buffers to bind groups for the variants of the
- [`prepare_preprocess_pipelines`](#prepare_preprocess_pipelines) - A system that specializes the pipelines relating to mesh preprocessing if
- [`unpack_bins`](#unpack_bins) - A rendering system that invokes a compute shader for each batch set in order
- [`write_mesh_culling_data_buffer`](#write_mesh_culling_data_buffer) - Writes the information needed to do GPU mesh culling to the GPU.

---

## bevy_pbr::render::gpu_preprocess::BinUnpackingBindGroups

*Struct*

A resource, part of the render world, that stores all the bind groups for
the bin unpacking shader.

There will be one such bind group for each combination of view, phase, and
mesh indexed-ness.

**Tuple Struct**: `(bevy_platform::collections::HashMap<bevy_render::SceneUnpackingBuffersKey, ViewPhaseBinUnpackingBindGroups>)`

**Traits:** Resource

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::gpu_preprocess::BinUnpackingPipeline

*Struct*

The pipeline for the `unpack_bins` compute shader.

**Fields:**
- `bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - The layout of the single bind group for that shader.
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The shader asset handle.
- `pipeline_id: Option<bevy_render::CachedComputePipelineId>` - The pipeline ID for the compute shader.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, _: <Self as >::Key) -> ComputePipelineDescriptor`



## bevy_pbr::render::gpu_preprocess::BuildIndirectParametersBindGroups

*Struct*

The bind groups for the compute shaders that reset indirect draw counts and
build indirect parameters.

There's one set of bind group for each phase. Phases are keyed off their
[`core::any::TypeId`].

**Tuple Struct**: `(bevy_utils::TypeIdHashMap<PhaseBuildIndirectParametersBindGroups>)`

**Methods:**

- `fn new() -> BuildIndirectParametersBindGroups` - Creates a new, empty [`BuildIndirectParametersBindGroups`] table.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::gpu_preprocess::BuildIndirectParametersPipeline

*Struct*

The pipeline for the indirect parameter building shader.

**Fields:**
- `bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - The bind group layout for the compute shader.
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The shader asset handle.
- `pipeline_id: Option<bevy_render::CachedComputePipelineId>` - The pipeline ID for the compute shader.

**Trait Implementations:**

- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> ComputePipelineDescriptor`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::gpu_preprocess::BuildIndirectParametersPipelineKey

*Struct*

Specifies variants of the indirect parameter building shader.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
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
- `fn iter(self: &Self) -> $crate::iter::Iter<BuildIndirectParametersPipelineKey>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<BuildIndirectParametersPipelineKey>` - Yield a set of contained named flags values.

**Traits:** Eq, PublicFlags, Copy

**Trait Implementations:**

- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> BuildIndirectParametersPipelineKey`
  - `fn all_named() -> BuildIndirectParametersPipelineKey`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: BuildIndirectParametersPipelineKey) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.



## bevy_pbr::render::gpu_preprocess::GpuMeshPreprocessPlugin

*Struct*

A plugin that builds mesh uniforms on GPU.

This will only be added if the platform supports compute shaders (e.g. not
on WebGL 2).

**Fields:**
- `use_gpu_instance_buffer_builder: bool` - Whether we're building [`MeshUniform`]s on GPU.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_pbr::render::gpu_preprocess::PhaseBuildIndirectParametersBindGroups

*Struct*

The per-phase set of bind groups for the compute shaders that reset indirect
draw counts and build indirect parameters.



## bevy_pbr::render::gpu_preprocess::PhasePreprocessBindGroups

*Enum*

The compute shader bind group for the mesh preprocessing step for a single
render phase on a single view.

**Variants:**
- `Direct(bevy_render::BindGroup)` - The bind group used for the single invocation of the compute shader when
- `IndirectFrustumCulling{ indexed: Option<bevy_render::BindGroup>, non_indexed: Option<bevy_render::BindGroup> }` - The bind groups used for the compute shader when indirect drawing is
- `IndirectOcclusionCulling{ early_indexed: Option<bevy_render::BindGroup>, early_non_indexed: Option<bevy_render::BindGroup>, late_indexed: Option<bevy_render::BindGroup>, late_non_indexed: Option<bevy_render::BindGroup> }` - The bind groups used for the compute shader when indirect drawing is

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::gpu_preprocess::PreprocessBindGroups

*Struct*

The compute shader bind group for the mesh preprocessing pass for each
render phase.

This goes on the view. It maps the [`core::any::TypeId`] of a render phase
(e.g.  [`bevy_core_pipeline::core_3d::Opaque3d`]) to the
[`PhasePreprocessBindGroups`] for that phase.

**Tuple Struct**: `(bevy_utils::TypeIdHashMap<PhasePreprocessBindGroups>)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_pbr::render::gpu_preprocess::PreprocessPhasePipelines

*Struct*

Compute shader pipelines for a specific phase: early, late, or main.

The distinction between these phases is relevant for occlusion culling.

**Fields:**
- `reset_indirect_batch_sets: ResetIndirectBatchSetsPipeline` - The pipeline that resets the indirect draw counts used in
- `gpu_occlusion_culling_build_indexed_indirect_params: BuildIndirectParametersPipeline` - The pipeline used for indexed indirect parameter building.
- `gpu_occlusion_culling_build_non_indexed_indirect_params: BuildIndirectParametersPipeline` - The pipeline used for non-indexed indirect parameter building.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::gpu_preprocess::PreprocessPipeline

*Struct*

The pipeline for the GPU mesh preprocessing shader.

**Fields:**
- `bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - The bind group layout for the compute shader.
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The shader asset handle.
- `pipeline_id: Option<bevy_render::CachedComputePipelineId>` - The pipeline ID for the compute shader.

**Trait Implementations:**

- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> ComputePipelineDescriptor`



## bevy_pbr::render::gpu_preprocess::PreprocessPipelineKey

*Struct*

Specifies variants of the mesh preprocessing shader.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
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
- `fn iter(self: &Self) -> $crate::iter::Iter<PreprocessPipelineKey>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<PreprocessPipelineKey>` - Yield a set of contained named flags values.

**Traits:** Eq, PublicFlags, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> PreprocessPipelineKey`
  - `fn all_named() -> PreprocessPipelineKey`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: PreprocessPipelineKey) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.



## bevy_pbr::render::gpu_preprocess::PreprocessPipelines

*Struct*

The compute shader pipelines for the GPU mesh preprocessing and indirect
parameter building passes.

**Fields:**
- `direct_preprocess: PreprocessPipeline` - The pipeline used for CPU culling. This pipeline doesn't populate
- `gpu_frustum_culling_preprocess: PreprocessPipeline` - The pipeline used for mesh preprocessing when GPU frustum culling is in
- `early_gpu_occlusion_culling_preprocess: PreprocessPipeline` - The pipeline used for the first phase of occlusion culling.
- `late_gpu_occlusion_culling_preprocess: PreprocessPipeline` - The pipeline used for the second phase of occlusion culling.
- `gpu_frustum_culling_build_indexed_indirect_params: BuildIndirectParametersPipeline` - The pipeline that builds indirect draw parameters for indexed meshes,
- `gpu_frustum_culling_build_non_indexed_indirect_params: BuildIndirectParametersPipeline` - The pipeline that builds indirect draw parameters for non-indexed
- `early_phase: PreprocessPhasePipelines` - Compute shader pipelines for the early prepass phase that draws meshes
- `late_phase: PreprocessPhasePipelines` - Compute shader pipelines for the late prepass phase that draws meshes
- `main_phase: PreprocessPhasePipelines` - Compute shader pipelines for the main color phase.
- `bin_unpacking: BinUnpackingPipeline` - Compute shader pipelines for the bin unpacking step.
- `uniform_allocation: UniformAllocationPipelines` - Compute shader pipelines for the uniform allocation step.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`



## bevy_pbr::render::gpu_preprocess::ResetIndirectBatchSetsPipeline

*Struct*

The pipeline for the batch set count reset shader.

This shader resets the indirect batch set count to 0 for each view. It runs
in between every phase (early, late, and main).

**Fields:**
- `bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - The bind group layout for the compute shader.
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The shader asset handle.
- `pipeline_id: Option<bevy_render::CachedComputePipelineId>` - The pipeline ID for the compute shader.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, _: <Self as >::Key) -> ComputePipelineDescriptor`



## bevy_pbr::render::gpu_preprocess::SkipGpuPreprocess

*Struct*

Stops the `GpuPreprocessNode` attempting to generate the buffer for this view
useful to avoid duplicating effort if the bind group is shared between views

**Unit Struct**

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::gpu_preprocess::UniformAllocationBindGroups

*Struct*

A resource, part of the render world, that stores all the bind groups for
the uniform allocation shader.

There will be one such bind group for each combination of view, phase, and
mesh indexed-ness.

**Tuple Struct**: `(bevy_platform::collections::HashMap<bevy_render::SceneUnpackingBuffersKey, ViewPhaseUniformAllocationBindGroups>)`

**Traits:** Resource

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_pbr::render::gpu_preprocess::UniformAllocationFanPipeline

*Struct*

The pipeline for the third step of the `allocate_uniforms` shader.

This step is skipped if the number of bins in the batch set is 256 or fewer.

**Fields:**
- `bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - The bind group layout, shared among all the uniform allocation
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The shader, also shared among all uniform allocation pipelines.
- `pipeline_id_fan: Option<bevy_render::CachedComputePipelineId>` - The pipeline ID for the third step of the `allocate_uniforms` shader.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, _: <Self as >::Key) -> ComputePipelineDescriptor`



## bevy_pbr::render::gpu_preprocess::UniformAllocationGlobalScanPipeline

*Struct*

The pipeline for the second step of the `allocate_uniforms` shader.

This step is skipped if the number of bins in the batch set is 256 or fewer.

**Fields:**
- `bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - The bind group layout, shared among all the uniform allocation
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The shader, also shared among all uniform allocation pipelines.
- `pipeline_id_global_scan: Option<bevy_render::CachedComputePipelineId>` - The pipeline ID for the second step of the `allocate_uniforms` shader.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, _: <Self as >::Key) -> ComputePipelineDescriptor`



## bevy_pbr::render::gpu_preprocess::UniformAllocationLocalScanPipeline

*Struct*

The pipeline for the first step of the `allocate_uniforms` shader.

**Fields:**
- `bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - The bind group layout, shared among all the uniform allocation
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The shader, also shared among all uniform allocation pipelines.
- `pipeline_id_local_scan: Option<bevy_render::CachedComputePipelineId>` - The pipeline ID for the first step of the `allocate_uniforms` shader.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, _: <Self as >::Key) -> ComputePipelineDescriptor`



## bevy_pbr::render::gpu_preprocess::UniformAllocationPipelines

*Struct*

Pipelines for the `allocate_uniforms` compute shader.

This shader has three steps, so we have three pipelines.

Although the `Handle<Shader>` is the same among these three pipelines, they
have to be separate so that the `SpecializedComputePipeline` implementation
on each sub-pipeline can access it.

**Fields:**
- `local_scan: UniformAllocationLocalScanPipeline` - The pipeline for step 1: local scan.
- `global_scan: UniformAllocationGlobalScanPipeline` - The pipeline for step 2: global scan.
- `fan: UniformAllocationFanPipeline` - The pipeline for step 3: fan.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::gpu_preprocess::ViewPhaseBinUnpackingBindGroup

*Struct*

The bind group for the `unpack_bins` shader for a single combination of
view, phase, and mesh indexed-ness.

**Fields:**
- `metadata_index: bevy_render::BinUnpackingMetadataIndex` - The index of the metadata in the
- `bind_group: bevy_render::BindGroup` - The actual shader bind group.
- `mesh_instance_count: u32` - The number of mesh instances of the appropriate type (indexed or

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::gpu_preprocess::ViewPhaseBinUnpackingBindGroups

*Struct*

The bind groups for the `unpack_bins` shader for a single (view, phase)
combination.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::gpu_preprocess::ViewPhaseUniformAllocationBindGroup

*Struct*

The bind group for the `allocate_uniforms` shader for a single combination
of view, phase, and mesh indexed-ness.

**Fields:**
- `metadata_index: bevy_render::UniformAllocationMetadataIndex` - The index of the metadata in the
- `bind_group: bevy_render::BindGroup` - The actual shader bind group.
- `bin_count: u32` - The total number of bins in this batch set.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::gpu_preprocess::ViewPhaseUniformAllocationBindGroups

*Struct*

The bind groups for the `allocate_uniforms` shader for a single (view,
phase) combination.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::gpu_preprocess::allocate_uniforms

*Function*

A rendering system that invokes a compute shader for each batch set in order
to determine where `MeshUniform`s should be placed.

This shader exists because a single batch set could contain many meshes. By
performing this on the GPU, we avoid having to traverse every visible mesh
on the CPU every frame.

```rust
fn allocate_uniforms(current_view: bevy_render::ViewQuery<Option<&super::ViewLightEntities>, bevy_ecs::Without<SkipGpuPreprocess>>, view_query: bevy_ecs::Query<&bevy_render::ExtractedView, bevy_ecs::Without<SkipGpuPreprocess>>, light_query: bevy_ecs::Query<&crate::LightEntity>, batched_instance_buffers: bevy_ecs::Res<bevy_render::BatchedInstanceBuffers<crate::MeshUniform, crate::MeshInputUniform>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, preprocess_pipelines: bevy_ecs::Res<PreprocessPipelines>, uniform_allocation_bind_groups: bevy_ecs::Res<UniformAllocationBindGroups>, render_context: bevy_render::RenderContext)
```



## bevy_pbr::render::gpu_preprocess::early_gpu_preprocess

*Function*

```rust
fn early_gpu_preprocess(current_view: bevy_render::ViewQuery<Option<&super::ViewLightEntities>, bevy_ecs::Without<SkipGpuPreprocess>>, view_query: bevy_ecs::Query<(&bevy_render::ExtractedView, Option<&PreprocessBindGroups>, Option<&bevy_render::ViewUniformOffset>, bevy_ecs::Has<bevy_render::NoIndirectDrawing>, bevy_ecs::Has<bevy_render::occlusion_culling::OcclusionCulling>), bevy_ecs::Without<SkipGpuPreprocess>>, light_query: bevy_ecs::Query<&crate::LightEntity>, batched_instance_buffers: bevy_ecs::Res<bevy_render::BatchedInstanceBuffers<crate::MeshUniform, crate::MeshInputUniform>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, preprocess_pipelines: bevy_ecs::Res<PreprocessPipelines>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::render::gpu_preprocess::early_prepass_build_indirect_parameters

*Function*

A render graph system, run for each view, that builds the indirect
parameters for multi-draw indirect calls for the early prepass.

The early prepass is the prepass that draws objects that were visible in the
previous frame.

```rust
fn early_prepass_build_indirect_parameters(current_view: bevy_render::ViewQuery<&bevy_render::ExtractedView>, preprocess_pipelines: bevy_ecs::Res<PreprocessPipelines>, build_indirect_params_bind_groups: Option<bevy_ecs::Res<BuildIndirectParametersBindGroups>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, indirect_parameters_buffers: Option<bevy_ecs::Res<bevy_render::IndirectParametersBuffers>>, build_indirect_parameters_uniform_indices: bevy_ecs::Res<bevy_render::BuildIndirectParametersMetadata>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::render::gpu_preprocess::late_gpu_preprocess

*Function*

```rust
fn late_gpu_preprocess(current_view: bevy_render::ViewQuery<(&bevy_render::ExtractedView, &PreprocessBindGroups, &bevy_render::ViewUniformOffset), (bevy_ecs::Without<SkipGpuPreprocess>, bevy_ecs::Without<bevy_render::NoIndirectDrawing>, bevy_ecs::With<bevy_render::occlusion_culling::OcclusionCulling>, bevy_ecs::With<bevy_core_pipeline::DepthPrepass>)>, batched_instance_buffers: bevy_ecs::Res<bevy_render::BatchedInstanceBuffers<crate::MeshUniform, crate::MeshInputUniform>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, preprocess_pipelines: bevy_ecs::Res<PreprocessPipelines>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::render::gpu_preprocess::late_prepass_build_indirect_parameters

*Function*

A render graph system, run for each view, that builds the indirect
parameters for multi-draw indirect calls for the late prepass.

The late prepass is the prepass that draws objects that weren't visible in
the previous frame but became visible this frame (disocclusions). It'll be
skipped if occlusion culling is disabled.

```rust
fn late_prepass_build_indirect_parameters(current_view: bevy_render::ViewQuery<&bevy_render::ExtractedView>, preprocess_pipelines: bevy_ecs::Res<PreprocessPipelines>, build_indirect_params_bind_groups: Option<bevy_ecs::Res<BuildIndirectParametersBindGroups>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, indirect_parameters_buffers: Option<bevy_ecs::Res<bevy_render::IndirectParametersBuffers>>, build_indirect_parameters_uniform_indices: bevy_ecs::Res<bevy_render::BuildIndirectParametersMetadata>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::render::gpu_preprocess::main_build_indirect_parameters

*Function*

A render graph system, run for each view, that builds the indirect
parameters for multi-draw indirect calls for the main opaque and transparent
passes.

```rust
fn main_build_indirect_parameters(current_view: bevy_render::ViewQuery<&bevy_render::ExtractedView, bevy_ecs::Without<super::ShadowView>>, preprocess_pipelines: bevy_ecs::Res<PreprocessPipelines>, build_indirect_params_bind_groups: Option<bevy_ecs::Res<BuildIndirectParametersBindGroups>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, indirect_parameters_buffers: Option<bevy_ecs::Res<bevy_render::IndirectParametersBuffers>>, build_indirect_parameters_uniform_indices: bevy_ecs::Res<bevy_render::BuildIndirectParametersMetadata>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::render::gpu_preprocess::prepare_preprocess_bind_groups

*Function*

A system that attaches buffers to bind groups for the variants of the
compute shaders relating to mesh preprocessing.

```rust
fn prepare_preprocess_bind_groups(commands: bevy_ecs::Commands, views: bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_render::ExtractedView)>, view_depth_pyramids: bevy_ecs::Query<(&bevy_core_pipeline::ViewDepthPyramid, &bevy_core_pipeline::PreviousViewUniformOffset)>, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, batched_instance_buffers: bevy_ecs::Res<bevy_render::BatchedInstanceBuffers<crate::MeshUniform, crate::MeshInputUniform>>, indirect_parameters_buffers: bevy_ecs::Res<bevy_render::IndirectParametersBuffers>, indirect_parameters_build_jobs: bevy_ecs::Res<bevy_render::IndirectParametersBuildJobs>, scene_unpacking_buffers: bevy_ecs::Res<bevy_render::SceneUnpackingBuffers>, mesh_culling_data_buffer: bevy_ecs::Res<crate::MeshCullingDataBuffer>, visibility_ranges: bevy_ecs::Res<bevy_render::RenderVisibilityRanges>, view_uniforms: bevy_ecs::Res<bevy_render::ViewUniforms>, previous_view_uniforms: bevy_ecs::Res<bevy_core_pipeline::PreviousViewUniforms>, pipelines: bevy_ecs::Res<PreprocessPipelines>, bin_unpacking_bind_groups: bevy_ecs::ResMut<BinUnpackingBindGroups>, uniform_allocation_bind_groups: bevy_ecs::ResMut<UniformAllocationBindGroups>)
```



## bevy_pbr::render::gpu_preprocess::prepare_preprocess_pipelines

*Function*

A system that specializes the pipelines relating to mesh preprocessing if
necessary.

These pipelines include those corresponding to the mesh preprocessing shader
itself, in addition to those corresponding to the indirect batch set
resetting shader, the indirect parameters building shader, and the bin
unpacking shader.

```rust
fn prepare_preprocess_pipelines(pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, specialized_preprocess_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<PreprocessPipeline>>, specialized_reset_indirect_batch_sets_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<ResetIndirectBatchSetsPipeline>>, specialized_build_indirect_parameters_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<BuildIndirectParametersPipeline>>, specialized_bin_unpacking_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<BinUnpackingPipeline>>, specialized_uniform_allocation_local_scan_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<UniformAllocationLocalScanPipeline>>, specialized_uniform_allocation_global_scan_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<UniformAllocationGlobalScanPipeline>>, specialized_uniform_allocation_fan_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<UniformAllocationFanPipeline>>, preprocess_pipelines: bevy_ecs::ResMut<PreprocessPipelines>, gpu_preprocessing_support: bevy_ecs::Res<bevy_render::GpuPreprocessingSupport>)
```



## bevy_pbr::render::gpu_preprocess::unpack_bins

*Function*

A rendering system that invokes a compute shader for each batch set in order
to generate preprocessing jobs for the subsequent mesh preprocessing shader.

This shader exists because performing the unpack operation on the CPU is
slow when there are many entities. By caching the bins on the GPU from frame
to frame, we avoid having to perform a CPU-side traversal of every mesh
instance every frame.

```rust
fn unpack_bins(current_view: bevy_render::ViewQuery<Option<&super::ViewLightEntities>, bevy_ecs::Without<SkipGpuPreprocess>>, view_query: bevy_ecs::Query<&bevy_render::ExtractedView, bevy_ecs::Without<SkipGpuPreprocess>>, light_query: bevy_ecs::Query<&crate::LightEntity>, batched_instance_buffers: bevy_ecs::Res<bevy_render::BatchedInstanceBuffers<crate::MeshUniform, crate::MeshInputUniform>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, preprocess_pipelines: bevy_ecs::Res<PreprocessPipelines>, bin_unpacking_bind_groups: bevy_ecs::Res<BinUnpackingBindGroups>, render_context: bevy_render::RenderContext)
```



## bevy_pbr::render::gpu_preprocess::write_mesh_culling_data_buffer

*Function*

Writes the information needed to do GPU mesh culling to the GPU.

```rust
fn write_mesh_culling_data_buffer(render_device: bevy_ecs::Res<bevy_render::RenderDevice>, render_queue: bevy_ecs::Res<bevy_render::RenderQueue>, mesh_culling_data_buffer: bevy_ecs::ResMut<crate::MeshCullingDataBuffer>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, sparse_buffer_update_jobs: bevy_ecs::ResMut<bevy_render::SparseBufferUpdateJobs>, sparse_buffer_update_bind_groups: bevy_ecs::ResMut<bevy_render::SparseBufferUpdateBindGroups>, sparse_buffer_update_pipelines: bevy_ecs::Res<bevy_render::SparseBufferUpdatePipelines>)
```



