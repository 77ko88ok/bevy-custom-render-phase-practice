**bevy_core_pipeline > mip_generation**

# Module: mip_generation

## Contents

**Modules**

- [`experimental`](#experimental) - Experimental functionality related to mipmap generation.

**Structs**

- [`DownsamplePipeline`](#downsamplepipeline) - The single-pass downsampling compute pipeline for color textures.
- [`DownsamplePipelineKey`](#downsamplepipelinekey) - Selects a variant of the [`DownsamplePipeline`].
- [`DownsampleShaders`](#downsampleshaders) - A resource that stores the shaders that perform downsampling.
- [`DownsamplingConstants`](#downsamplingconstants) - Constants for the single-pass downsampling shader generated on the CPU and
- [`MipGenerationJobs`](#mipgenerationjobs) - A render-world resource that stores a list of [`Image`]s that will have
- [`MipGenerationPhase`](#mipgenerationphase) - The list of [`Image`]s that will have mipmaps generated for them during a
- [`MipGenerationPhaseId`](#mipgenerationphaseid) - Identifies a *phase* during which mipmaps will be generated for an image.
- [`MipGenerationPipelines`](#mipgenerationpipelines) - Stores the pipelines and bind groups for each image that has mipmaps
- [`MipGenerationPlugin`](#mipgenerationplugin) - A plugin that allows Bevy to repeatedly downsample textures to create

**Enums**

- [`DownsamplePass`](#downsamplepass) - One of the two dispatches of the single-pass downsampling shader.

**Functions**

- [`can_combine_downsampling_bind_groups`](#can_combine_downsampling_bind_groups) - Returns true if the current platform can use a single bind group for
- [`generate_mips_for_phase`](#generate_mips_for_phase) - Generates mipmaps for all images in a [`MipGenerationPhaseId`].

---

## bevy_core_pipeline::mip_generation::DownsamplePass

*Enum*

One of the two dispatches of the single-pass downsampling shader.

Note that, despite the name, the single-pass downsampling shader has two
passes, not one. This is because WGSL doesn't presently support
globally-coherent buffers; the only way to have a synchronization point is
to issue a second dispatch.

**Variants:**
- `First` - Produces mip levels 1 to 6.
- `Second` - Produces mip levels 7 to 12.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_core_pipeline::mip_generation::DownsamplePipeline

*Struct*

The single-pass downsampling compute pipeline for color textures.

Specialize it with [`SpecializedComputePipelines`] and a
[`DownsamplePipelineKey`], once per [`DownsamplePass`].

**Methods:**

- `fn supports_texture_format(format: TextureFormat) -> bool` - Returns true if the shader can downsample textures in `format`.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`
- **SpecializedComputePipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> ComputePipelineDescriptor`



## bevy_core_pipeline::mip_generation::DownsamplePipelineKey

*Struct*

Selects a variant of the [`DownsamplePipeline`].

**Fields:**
- `texture_format: bevy_render::TextureFormat` - The format of the texture to downsample.
- `array_texture: bool` - True if the texture is a 2D array texture, such as a cubemap.
- `combine_bind_groups: bool` - True if both passes share a single bind group.
- `pass: DownsamplePass` - The pass that this pipeline runs.

**Methods:**

- `fn bind_group_layout(self: &Self) -> BindGroupLayoutDescriptor` - Returns the [`BindGroupLayoutDescriptor`] for the pipeline that this

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_core_pipeline::mip_generation::DownsampleShaders

*Struct*

A resource that stores the shaders that perform downsampling.

**Fields:**
- `depth: bevy_asset::Handle<bevy_shader::Shader>` - The experimental shader that downsamples depth
- `general: bevy_asset::Handle<bevy_shader::Shader>` - The shader that performs downsampling of color textures

**Traits:** Resource

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::mip_generation::DownsamplingConstants

*Struct*

Constants for the single-pass downsampling shader generated on the CPU and
read on the GPU.

These constants are stored within a uniform buffer. There's one such uniform
buffer per image.

**Fields:**
- `mips: u32` - The number of mip levels that this image possesses.
- `inverse_input_size: bevy_math::Vec2` - The reciprocal of the size of the first mipmap level for this texture.
- `_padding: u32` - Padding.

**Traits:** ShaderSize, Copy

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_core_pipeline::mip_generation::MipGenerationJobs

*Struct*

A render-world resource that stores a list of [`Image`]s that will have
mipmaps generated for them.

You can add images to this list via the [`MipGenerationJobs::add`] method,
in the render world. Note that this, by itself, isn't enough to generate
the mipmaps; you must also add a [`generate_mips_for_phase`] system to the render schedule.

This resource exists only in the render world, not the main world.
Therefore, you typically want to place images in this resource in a system
that runs in the [`bevy_render::ExtractSchedule`] of the
[`bevy_render::RenderApp`].

See `dynamic_mip_generation` for an example of usage.

**Tuple Struct**: `(bevy_platform::collections::HashMap<MipGenerationPhaseId, MipGenerationPhase>)`

**Methods:**

- `fn add<impl Into<AssetId<Image>>>(self: & mut Self, phase: MipGenerationPhaseId, image: impl Trait)` - Schedules the generation of mipmaps for an image.

**Traits:** Resource

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_core_pipeline::mip_generation::MipGenerationPhase

*Struct*

The list of [`Image`]s that will have mipmaps generated for them during a
specific phase.

The [`MipGenerationJobs`] resource stores one of these lists per mipmap
generation phase.

To add images to this list, use [`MipGenerationJobs::add`] in a render app
system.

**Tuple Struct**: `(Vec<bevy_asset::AssetId<bevy_image::Image>>)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_core_pipeline::mip_generation::MipGenerationPhaseId

*Struct*

Identifies a *phase* during which mipmaps will be generated for an image.

Sometimes, mipmaps must be generated at a specific time during the rendering
process. This typically occurs when a camera renders to the image and then
the image is sampled later in the frame as a second camera renders the
scene. In this case, the mipmaps must be generated after the first camera
renders to the image rendered to but before the second camera's rendering
samples the image. To express these kinds of dependencies, you group images
into *phases* and schedule systems that call [`generate_mips_for_phase`]
targeting each phase at the appropriate time.

Each phase has an ID, which is an arbitrary 32-bit integer. You may specify
any value you wish as a phase ID, so long as the system that calls
[`generate_mips_for_phase`] uses the same ID.

**Tuple Struct**: `(u32)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_core_pipeline::mip_generation::MipGenerationPipelines

*Struct*

Stores the pipelines and bind groups for each image that has mipmaps
generated for it.

The `prepare_mip_generator_pipelines` system adds an entry when an image is
first scheduled and removes it on the first frame the image isn't.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_core_pipeline::mip_generation::MipGenerationPlugin

*Struct*

A plugin that allows Bevy to repeatedly downsample textures to create
mipmaps.

Generation of mipmaps happens on the GPU.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::mip_generation::can_combine_downsampling_bind_groups

*Function*

Returns true if the current platform can use a single bind group for
single-pass downsampling.

If this platform must use two separate bind groups, one for each pass, this
function returns false.

```rust
fn can_combine_downsampling_bind_groups(render_adapter: &bevy_render::RenderAdapter, render_device: &bevy_render::RenderDevice) -> bool
```



## Module: experimental

Experimental functionality related to mipmap generation.

Currently, this consists only of hierarchical Z buffer generation.



## bevy_core_pipeline::mip_generation::generate_mips_for_phase

*Function*

Generates mipmaps for all images in a [`MipGenerationPhaseId`].

This function should be called from within a render system to generate
mipmaps for all images that have been enqueued for the specified phase.
The phased nature of mipmap generation allows precise control over the time
when mipmaps are generated for each image. Your system should be ordered
so that the mipmaps will be generated after any passes that *write* to the
images in question but before any shaders that *read* from those images
execute.

See `dynamic_mip_generation` for an example of use.

```rust
fn generate_mips_for_phase(phase_id: MipGenerationPhaseId, mip_generation_jobs: &MipGenerationJobs, pipeline_cache: &bevy_render::PipelineCache, mip_generation_pipelines: &MipGenerationPipelines, gpu_images: &bevy_render::render_asset::RenderAssets<bevy_render::texture::GpuImage>, ctx: & mut bevy_render::RenderContext)
```



