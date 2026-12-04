**bevy_core_pipeline > tonemapping**

# Module: tonemapping

## Contents

**Structs**

- [`TonemappingLuts`](#tonemappingluts) - 3D LUT (look up table) textures used for tonemapping
- [`TonemappingPipeline`](#tonemappingpipeline)
- [`TonemappingPipelineKey`](#tonemappingpipelinekey)
- [`TonemappingPipelineKeyFlags`](#tonemappingpipelinekeyflags) - Various flags describing what tonemapping needs to do.
- [`TonemappingPlugin`](#tonemappingplugin)
- [`ViewTonemappingPipeline`](#viewtonemappingpipeline)

**Functions**

- [`check_tonemapping_none`](#check_tonemapping_none) - Warns when a camera has [`Tonemapping::None`] together with
- [`get_lut_bind_group_layout_entries`](#get_lut_bind_group_layout_entries)
- [`get_lut_bindings`](#get_lut_bindings)
- [`init_tonemapping_pipeline`](#init_tonemapping_pipeline)
- [`lut_placeholder`](#lut_placeholder)
- [`prepare_view_tonemapping_pipelines`](#prepare_view_tonemapping_pipelines)

---

## bevy_core_pipeline::tonemapping::TonemappingLuts

*Struct*

3D LUT (look up table) textures used for tonemapping

**Fields:**
- `blender_filmic: bevy_asset::Handle<bevy_image::Image>`
- `agx: bevy_asset::Handle<bevy_image::Image>`
- `tony_mc_mapface: bevy_asset::Handle<bevy_image::Image>`

**Traits:** Resource

**Trait Implementations:**

- **ExtractResource**
  - `fn extract_resource(source: &<Self as >::Source) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_core_pipeline::tonemapping::TonemappingPipeline

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`



## bevy_core_pipeline::tonemapping::TonemappingPipelineKey

*Struct*

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_core_pipeline::tonemapping::TonemappingPipelineKeyFlags

*Struct*

Various flags describing what tonemapping needs to do.

This allows the shader to skip unneeded steps.

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> $crate::iter::Iter<TonemappingPipelineKeyFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<TonemappingPipelineKeyFlags>` - Yield a set of contained named flags values.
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

**Traits:** Eq, Copy, PublicFlags

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> TonemappingPipelineKeyFlags`
  - `fn all_named() -> TonemappingPipelineKeyFlags`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: TonemappingPipelineKeyFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## bevy_core_pipeline::tonemapping::TonemappingPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::tonemapping::ViewTonemappingPipeline

*Struct*

**Tuple Struct**: `()`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::tonemapping::check_tonemapping_none

*Function*

Warns when a camera has [`Tonemapping::None`] together with
[`DebandDither::Enabled`] or a non-default [`ColorGrading`], since neither
has any effect without tonemapping.

```rust
fn check_tonemapping_none(cameras: Query<(NameOrEntity, &Tonemapping, Option<&DebandDither>, Option<&bevy_render::ColorGrading>), (With<bevy_camera::Camera>, Or<(Changed<Tonemapping>, Changed<DebandDither>, Changed<bevy_render::ColorGrading>)>)>)
```



## bevy_core_pipeline::tonemapping::get_lut_bind_group_layout_entries

*Function*

```rust
fn get_lut_bind_group_layout_entries() -> [BindGroupLayoutEntryBuilder; 2]
```



## bevy_core_pipeline::tonemapping::get_lut_bindings

*Function*

```rust
fn get_lut_bindings<'a>(images: &'a bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>, tonemapping_luts: &'a TonemappingLuts, tonemapping: &Tonemapping, fallback_image: &'a bevy_render::FallbackImage) -> (&'a TextureView, &'a Sampler)
```



## bevy_core_pipeline::tonemapping::init_tonemapping_pipeline

*Function*

```rust
fn init_tonemapping_pipeline(commands: Commands, render_device: Res<bevy_render::renderer::RenderDevice>, fullscreen_shader: Res<crate::FullscreenShader>, asset_server: Res<bevy_asset::AssetServer>)
```



## bevy_core_pipeline::tonemapping::lut_placeholder

*Function*

```rust
fn lut_placeholder() -> bevy_image::Image
```



## bevy_core_pipeline::tonemapping::prepare_view_tonemapping_pipelines

*Function*

```rust
fn prepare_view_tonemapping_pipelines(commands: Commands, pipeline_cache: Res<PipelineCache>, pipelines: ResMut<SpecializedRenderPipelines<TonemappingPipeline>>, upscaling_pipeline: Res<TonemappingPipeline>, view_targets: Query<(Entity, &bevy_render::ExtractedView, Option<&Tonemapping>, Option<&DebandDither>), With<bevy_render::ViewTarget>>)
```



