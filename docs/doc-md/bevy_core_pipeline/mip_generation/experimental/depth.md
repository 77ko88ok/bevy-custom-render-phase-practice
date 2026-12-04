**bevy_core_pipeline > mip_generation > experimental > depth**

# Module: mip_generation::experimental::depth

## Contents

**Structs**

- [`DepthPyramidDummyTexture`](#depthpyramiddummytexture) - Stores a placeholder texture that can be bound to a depth pyramid binding if
- [`DownsampleDepthPipeline`](#downsampledepthpipeline) - A single depth downsample pipeline.
- [`DownsampleDepthPipelineKey`](#downsampledepthpipelinekey) - Uniquely identifies a configuration of the downsample depth shader.
- [`DownsampleDepthPipelines`](#downsampledepthpipelines) - Stores all depth buffer downsampling pipelines.
- [`ViewDepthPyramid`](#viewdepthpyramid) - Stores a hierarchical Z-buffer for a view, which is a series of mipmaps
- [`ViewDownsampleDepthBindGroup`](#viewdownsampledepthbindgroup) - The bind group that we use to attach the depth buffer and depth pyramid for

**Functions**

- [`create_depth_pyramid_dummy_texture`](#create_depth_pyramid_dummy_texture) - Creates a placeholder texture that can be bound to a depth pyramid binding
- [`create_downsample_depth_pipelines`](#create_downsample_depth_pipelines) - Creates the [`DownsampleDepthPipelines`] if downsampling is supported on the
- [`early_downsample_depth`](#early_downsample_depth) - Produces a hierarchical Z-buffer (depth pyramid) for occlusion culling.
- [`init_depth_pyramid_dummy_texture`](#init_depth_pyramid_dummy_texture)
- [`late_downsample_depth`](#late_downsample_depth) - Produces a hierarchical Z-buffer (depth pyramid) for occlusion culling.
- [`prepare_downsample_depth_view_bind_groups`](#prepare_downsample_depth_view_bind_groups) - Creates the [`ViewDownsampleDepthBindGroup`]s for all views with occlusion
- [`prepare_view_depth_pyramids`](#prepare_view_depth_pyramids) - Creates depth pyramids for views that have occlusion culling enabled.

**Constants**

- [`DEPTH_PYRAMID_MIP_COUNT`](#depth_pyramid_mip_count) - The maximum number of mip levels that we can produce.

---

## bevy_core_pipeline::mip_generation::experimental::depth::DEPTH_PYRAMID_MIP_COUNT

*Constant*: `usize`

The maximum number of mip levels that we can produce.

2^12 is 4096, so that's the maximum size of the depth buffer that we
support.



## bevy_core_pipeline::mip_generation::experimental::depth::DepthPyramidDummyTexture

*Struct*

Stores a placeholder texture that can be bound to a depth pyramid binding if
no depth pyramid is needed.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_core_pipeline::mip_generation::experimental::depth::DownsampleDepthPipeline

*Struct*

A single depth downsample pipeline.

**Fields:**
- `bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - The bind group layout for this pipeline.
- `pipeline_id: Option<bevy_render::CachedComputePipelineId>` - A handle that identifies the compiled shader.

**Traits:** Resource

**Trait Implementations:**

- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> ComputePipelineDescriptor`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::mip_generation::experimental::depth::DownsampleDepthPipelineKey

*Struct*

Uniquely identifies a configuration of the downsample depth shader.

Note that meshlets maintain their downsample depth shaders on their own
and don't use this infrastructure; thus there's no flag for meshlets in
here, even though the shader has defines for it.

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
- `fn iter(self: &Self) -> $crate::iter::Iter<DownsampleDepthPipelineKey>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<DownsampleDepthPipelineKey>` - Yield a set of contained named flags values.

**Traits:** Copy, PublicFlags, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitOr**
  - `fn bitor(self: Self, other: DownsampleDepthPipelineKey) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> DownsampleDepthPipelineKey`
  - `fn all_named() -> DownsampleDepthPipelineKey`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.



## bevy_core_pipeline::mip_generation::experimental::depth::DownsampleDepthPipelines

*Struct*

Stores all depth buffer downsampling pipelines.

**Fields:**
- `first: DownsampleDepthPipeline` - The first pass of the pipeline, when the depth buffer is *not*
- `second: DownsampleDepthPipeline` - The second pass of the pipeline, when the depth buffer is *not*
- `first_multisample: DownsampleDepthPipeline` - The first pass of the pipeline, when the depth buffer is multisampled.
- `second_multisample: DownsampleDepthPipeline` - The second pass of the pipeline, when the depth buffer is multisampled.
- `sampler: bevy_render::Sampler` - The sampler that the depth downsampling shader uses to sample the depth

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::mip_generation::experimental::depth::ViewDepthPyramid

*Struct*

Stores a hierarchical Z-buffer for a view, which is a series of mipmaps
useful for efficient occlusion culling.

This will only be present on a view when occlusion culling is enabled.

**Fields:**
- `all_mips: bevy_render::TextureView` - A texture view containing the entire depth texture.
- `mips: [bevy_render::TextureView; 12]` - A series of texture views containing one mip level each.
- `mip_count: u32` - The total number of mipmap levels.

**Methods:**

- `fn new(render_device: &RenderDevice, texture_cache: & mut TextureCache, depth_pyramid_dummy_texture: &TextureView, size: UVec2, texture_label: &'static str, texture_view_label: &'static str) -> ViewDepthPyramid` - Allocates a new depth pyramid for a depth buffer with the given size.
- `fn create_bind_group<'a, R>(self: &'a Self, render_device: &RenderDevice, label: &'static str, bind_group_layout: &BindGroupLayout, source_image: R, sampler: &'a Sampler) -> BindGroup` - Creates a bind group that allows the depth buffer to be attached to the
- `fn downsample_depth_with_ctx(self: &Self, label: &str, ctx: & mut RenderContext, view_size: UVec2, downsample_depth_bind_group: &BindGroup, downsample_depth_first_pipeline: &ComputePipeline, downsample_depth_second_pipeline: &ComputePipeline)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::mip_generation::experimental::depth::ViewDownsampleDepthBindGroup

*Struct*

The bind group that we use to attach the depth buffer and depth pyramid for
a view to the `downsample_depth.wesl` shader.

This will only be present for a view if occlusion culling is enabled.

**Tuple Struct**: `()`

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_core_pipeline::mip_generation::experimental::depth::create_depth_pyramid_dummy_texture

*Function*

Creates a placeholder texture that can be bound to a depth pyramid binding
if no depth pyramid is needed.

```rust
fn create_depth_pyramid_dummy_texture(render_device: &bevy_render::RenderDevice, texture_label: &'static str, texture_view_label: &'static str) -> bevy_render::TextureView
```



## bevy_core_pipeline::mip_generation::experimental::depth::create_downsample_depth_pipelines

*Function*

Creates the [`DownsampleDepthPipelines`] if downsampling is supported on the
current platform.

```rust
fn create_downsample_depth_pipelines(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, specialized_compute_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<DownsampleDepthPipeline>>, gpu_preprocessing_support: bevy_ecs::Res<bevy_render::batching::gpu_preprocessing::GpuPreprocessingSupport>, downsample_depth_shader: bevy_ecs::Res<crate::mip_generation::DownsampleShaders>, has_run: bevy_ecs::Local<bool>)
```



## bevy_core_pipeline::mip_generation::experimental::depth::early_downsample_depth

*Function*

Produces a hierarchical Z-buffer (depth pyramid) for occlusion culling.

This runs the single-pass downsampling (SPD) shader with the *min* filter in
order to generate a series of mipmaps for the Z buffer. The resulting
hierarchical Z-buffer can be used for occlusion culling.

The *early* downsample depth pass is the first hierarchical Z-buffer stage,
which runs after the early prepass and before the late prepass. It prepares
the Z-buffer for the bounding box tests that the late mesh preprocessing
stage will perform.

This system won't do anything if occlusion culling isn't on.

```rust
fn early_downsample_depth(view: bevy_render::ViewQuery<(&ViewDepthPyramid, &ViewDownsampleDepthBindGroup, &bevy_render::ViewDepthStencilTexture, Option<&bevy_render::OcclusionCullingSubviewEntities>)>, shadow_view_query: bevy_ecs::Query<(&ViewDepthPyramid, &ViewDownsampleDepthBindGroup, &bevy_render::OcclusionCullingSubview)>, downsample_depth_pipelines: Option<bevy_ecs::Res<DownsampleDepthPipelines>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, ctx: bevy_render::RenderContext)
```



## bevy_core_pipeline::mip_generation::experimental::depth::init_depth_pyramid_dummy_texture

*Function*

```rust
fn init_depth_pyramid_dummy_texture(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>)
```



## bevy_core_pipeline::mip_generation::experimental::depth::late_downsample_depth

*Function*

Produces a hierarchical Z-buffer (depth pyramid) for occlusion culling.

This runs the single-pass downsampling (SPD) shader with the *min* filter in
order to generate a series of mipmaps for the Z buffer. The resulting
hierarchical Z-buffer can be used for occlusion culling.

The *late* downsample depth pass runs at the end of the main phase. It
prepares the Z-buffer for the occlusion culling that the early mesh
preprocessing phase of the *next* frame will perform.

This system won't do anything if occlusion culling isn't on.

```rust
fn late_downsample_depth(view: bevy_render::ViewQuery<(&ViewDepthPyramid, &ViewDownsampleDepthBindGroup, &bevy_render::ViewDepthStencilTexture, Option<&bevy_render::OcclusionCullingSubviewEntities>)>, shadow_view_query: bevy_ecs::Query<(&ViewDepthPyramid, &ViewDownsampleDepthBindGroup, &bevy_render::OcclusionCullingSubview)>, downsample_depth_pipelines: Option<bevy_ecs::Res<DownsampleDepthPipelines>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, ctx: bevy_render::RenderContext)
```



## bevy_core_pipeline::mip_generation::experimental::depth::prepare_downsample_depth_view_bind_groups

*Function*

Creates the [`ViewDownsampleDepthBindGroup`]s for all views with occlusion
culling enabled.

```rust
fn prepare_downsample_depth_view_bind_groups(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, downsample_depth_pipelines: bevy_ecs::Res<DownsampleDepthPipelines>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, view_depth_textures: bevy_ecs::Query<(bevy_ecs::entity::Entity, &ViewDepthPyramid, Option<&bevy_render::ViewDepthStencilTexture>, Option<&bevy_render::OcclusionCullingSubview>), bevy_ecs::Or<(bevy_ecs::With<bevy_render::ViewDepthStencilTexture>, bevy_ecs::With<bevy_render::OcclusionCullingSubview>)>>)
```



## bevy_core_pipeline::mip_generation::experimental::depth::prepare_view_depth_pyramids

*Function*

Creates depth pyramids for views that have occlusion culling enabled.

```rust
fn prepare_view_depth_pyramids(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, texture_cache: bevy_ecs::ResMut<bevy_render::texture::TextureCache>, depth_pyramid_dummy_texture: bevy_ecs::Res<DepthPyramidDummyTexture>, views: bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_render::ExtractedView), (bevy_ecs::With<bevy_render::OcclusionCulling>, bevy_ecs::prelude::Without<bevy_render::NoIndirectDrawing>)>, stale_views: bevy_ecs::Query<bevy_ecs::entity::Entity, (bevy_ecs::With<ViewDepthPyramid>, bevy_ecs::prelude::Without<bevy_render::OcclusionCulling>)>)
```



