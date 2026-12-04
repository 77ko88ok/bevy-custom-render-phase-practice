**bevy_pbr > medium**

# Module: medium

## Contents

**Structs**

- [`GpuScatteringMedium`](#gpuscatteringmedium) - The GPU representation of a [`ScatteringMedium`].
- [`ScatteringMediumSampler`](#scatteringmediumsampler) - The default sampler for all scattering media LUTs.

---

## bevy_pbr::medium::GpuScatteringMedium

*Struct*

The GPU representation of a [`ScatteringMedium`].

**Fields:**
- `terms: smallvec::SmallVec<[bevy_light::atmosphere::ScatteringTerm; 1]>` - The terms of the scattering medium.
- `falloff_resolution: u32` - The resolution at which to sample the falloff distribution of each
- `phase_resolution: u32` - The resolution at which to sample the phase function of each
- `density_lut: bevy_render::Texture` - The `density_lut`, a 2D `falloff_resolution x 2` LUT which contains the
- `density_lut_view: bevy_render::TextureView` - The default [`TextureView`] of the `density_lut`
- `scattering_lut: bevy_render::Texture` - The `scattering_lut`, a 2D `falloff_resolution x phase_resolution` LUT which
- `scattering_lut_view: bevy_render::TextureView` - The default [`TextureView`] of the `scattering_lut`

**Trait Implementations:**

- **RenderAsset**
  - `fn prepare_asset(source_asset: <Self as >::SourceAsset, _asset_id: AssetId<<Self as >::SourceAsset>, (render_device, render_queue): & mut SystemParamItem<<Self as >::Param>, _previous_asset: Option<&Self>) -> Result<Self, PrepareAssetError<<Self as >::SourceAsset>>`



## bevy_pbr::medium::ScatteringMediumSampler

*Struct*

The default sampler for all scattering media LUTs.

Just a bilinear clamp-to-edge sampler, nothing fancy.

**Tuple Struct**: `()`

**Methods:**

- `fn sampler(self: &Self) -> &Sampler`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



