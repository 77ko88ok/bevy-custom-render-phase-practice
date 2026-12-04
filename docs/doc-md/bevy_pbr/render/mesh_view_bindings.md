**bevy_pbr > render > mesh_view_bindings**

# Module: render::mesh_view_bindings

## Contents

**Structs**

- [`MeshPipelineViewLayout`](#meshpipelineviewlayout)
- [`MeshPipelineViewLayoutKey`](#meshpipelineviewlayoutkey) - A key that uniquely identifies a [`MeshPipelineViewLayout`].
- [`MeshPipelineViewLayouts`](#meshpipelineviewlayouts) - Stores the view layouts entries for creating bind group layouts of pipeline keys.
- [`MeshViewBindGroup`](#meshviewbindgroup)

**Functions**

- [`init_mesh_pipeline_view_layouts`](#init_mesh_pipeline_view_layouts)
- [`prepare_mesh_view_bind_groups`](#prepare_mesh_view_bind_groups)

**Constants**

- [`TONEMAPPING_LUT_SAMPLER_BINDING_INDEX`](#tonemapping_lut_sampler_binding_index)
- [`TONEMAPPING_LUT_TEXTURE_BINDING_INDEX`](#tonemapping_lut_texture_binding_index)

---

## bevy_pbr::render::mesh_view_bindings::MeshPipelineViewLayout

*Struct*

**Fields:**
- `main_layout: BindGroupLayoutDescriptor`
- `binding_array_layout: BindGroupLayoutDescriptor`
- `empty_layout: BindGroupLayoutDescriptor`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::mesh_view_bindings::MeshPipelineViewLayoutKey

*Struct*

A key that uniquely identifies a [`MeshPipelineViewLayout`].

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
- `fn iter(self: &Self) -> $crate::iter::Iter<MeshPipelineViewLayoutKey>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<MeshPipelineViewLayoutKey>` - Yield a set of contained named flags values.
- `fn label(self: &Self) -> String` - Builds a unique label for each layout based on the flags

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> MeshPipelineViewLayoutKey`
  - `fn all_named() -> MeshPipelineViewLayoutKey`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: MeshPipelineViewLayoutKey) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **From**
  - `fn from(value: Msaa) -> Self`
- **From**
  - `fn from(value: MeshPipelineKey) -> Self`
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
- **From**
  - `fn from(value: Option<&ViewPrepassTextures>) -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.



## bevy_pbr::render::mesh_view_bindings::MeshPipelineViewLayouts

*Struct*

Stores the view layouts entries for creating bind group layouts of pipeline keys.

**Methods:**

- `fn get_view_layout(self: &Self, layout_key: MeshPipelineViewLayoutKey) -> MeshPipelineViewLayout` - Get view bind group layout for the given key.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::mesh_view_bindings::MeshViewBindGroup

*Struct*

**Fields:**
- `main: BindGroup`
- `main_offsets: arrayvec::ArrayVec<u32, 7>`
- `binding_array: BindGroup`
- `empty: BindGroup`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::mesh_view_bindings::TONEMAPPING_LUT_SAMPLER_BINDING_INDEX

*Constant*: `u32`



## bevy_pbr::render::mesh_view_bindings::TONEMAPPING_LUT_TEXTURE_BINDING_INDEX

*Constant*: `u32`



## bevy_pbr::render::mesh_view_bindings::init_mesh_pipeline_view_layouts

*Function*

```rust
fn init_mesh_pipeline_view_layouts(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, render_adapter: bevy_ecs::Res<bevy_render::RenderAdapter>)
```



## bevy_pbr::render::mesh_view_bindings::prepare_mesh_view_bind_groups

*Function*

```rust
fn prepare_mesh_view_bind_groups(commands: bevy_ecs::Commands, (render_device, pipeline_cache, render_adapter): (bevy_ecs::Res<bevy_render::RenderDevice>, bevy_ecs::Res<PipelineCache>, bevy_ecs::Res<bevy_render::RenderAdapter>), mesh_pipeline: bevy_ecs::Res<crate::MeshPipeline>, shadow_samplers: bevy_ecs::Res<crate::ShadowSamplers>, (light_meta, global_clusterable_object_meta, fog_meta, view_uniforms): (bevy_ecs::Res<crate::LightMeta>, bevy_ecs::Res<crate::GlobalClusterableObjectMeta>, bevy_ecs::Res<crate::FogMeta>, bevy_ecs::Res<bevy_render::ViewUniforms>), views: bevy_ecs::Query<(bevy_ecs::entity::Entity, Option<&bevy_render::camera::ExtractedCamera>, &crate::ViewShadowBindings, &crate::ViewClusterBindings, &bevy_render::Msaa, Option<&crate::ScreenSpaceAmbientOcclusionResources>, Option<&bevy_core_pipeline::prepass::ViewPrepassTextures>, Option<&crate::ViewTransmissionTexture>, Option<&crate::AtmosphereTextures>, Option<&crate::AtmosphereBuffer>, &bevy_core_pipeline::Tonemapping, (Option<&crate::RenderViewLightProbes<bevy_light::EnvironmentMapLight>>, Option<&crate::RenderViewLightProbes<bevy_light::IrradianceVolume>>), bevy_ecs::query::Has<crate::ExtractedAtmosphere>, (&bevy_render::ViewUniformOffset, &crate::ViewLightsUniformOffset, &crate::ViewLightProbesUniformOffset, Option<&crate::ViewFogUniformOffset>, Option<&crate::ViewScreenSpaceReflectionsUniformOffset>, Option<&crate::ViewContactShadowsUniformOffset>, Option<&bevy_core_pipeline::OrderIndependentTransparencySettingsOffset>, bevy_ecs::query::Has<crate::ScreenSpaceTransmission>))>, (images, fallback_image, fallback_image_zero): (bevy_ecs::Res<bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>>, bevy_ecs::Res<bevy_render::FallbackImage>, bevy_ecs::Res<bevy_render::FallbackImageZero>), globals_buffer: bevy_ecs::Res<bevy_render::GlobalsBuffer>, tonemapping_luts: bevy_ecs::Res<bevy_core_pipeline::TonemappingLuts>, light_probes_buffer: bevy_ecs::Res<crate::LightProbesBuffer>, visibility_ranges: bevy_ecs::Res<bevy_render::RenderVisibilityRanges>, (ssr_buffer, contact_shadows_buffer, oit_buffers): (bevy_ecs::Res<crate::ScreenSpaceReflectionsBuffer>, bevy_ecs::Res<crate::ContactShadowsBuffer>, bevy_ecs::Res<bevy_core_pipeline::OitBuffers>), (decals_buffer, render_decals, atmosphere_sampler, blue_noise, area_light_luts, dfg_lut): (bevy_ecs::Res<crate::DecalsBuffer>, bevy_ecs::Res<crate::RenderClusteredDecals>, Option<bevy_ecs::Res<crate::AtmosphereSampler>>, bevy_ecs::Res<crate::Bluenoise>, bevy_ecs::Res<crate::AreaLightLuts>, bevy_ecs::Res<crate::DfgLut>), entries_cache: bevy_ecs::system::Local<Vec<BindGroupEntry>>, entries_binding_array_cache: bevy_ecs::system::Local<Vec<BindGroupEntry>>)
```



