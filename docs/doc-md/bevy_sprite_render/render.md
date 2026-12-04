**bevy_sprite_render > render**

# Module: render

## Contents

**Structs**

- [`DrawSpriteBatch`](#drawspritebatch)
- [`ExtractedSlice`](#extractedslice)
- [`ExtractedSlices`](#extractedslices)
- [`ExtractedSprite`](#extractedsprite)
- [`ExtractedSprites`](#extractedsprites)
- [`ImageBindGroups`](#imagebindgroups)
- [`SetSpriteTextureBindGroup`](#setspritetexturebindgroup)
- [`SetSpriteViewBindGroup`](#setspriteviewbindgroup)
- [`SpriteAssetEvents`](#spriteassetevents)
- [`SpriteBatch`](#spritebatch)
- [`SpriteBatches`](#spritebatches)
- [`SpriteMeta`](#spritemeta)
- [`SpritePipeline`](#spritepipeline)
- [`SpritePipelineKey`](#spritepipelinekey)
- [`SpriteViewBindGroup`](#spriteviewbindgroup)

**Enums**

- [`ExtractedSpriteKind`](#extractedspritekind)

**Functions**

- [`extract_sprite_events`](#extract_sprite_events)
- [`init_sprite_pipeline`](#init_sprite_pipeline)
- [`prepare_sprite_image_bind_groups`](#prepare_sprite_image_bind_groups)
- [`prepare_sprite_view_bind_groups`](#prepare_sprite_view_bind_groups)
- [`queue_sprites`](#queue_sprites)

**Type Aliases**

- [`DrawSprite`](#drawsprite) - [`RenderCommand`] for sprite rendering.

---

## bevy_sprite_render::render::DrawSprite

*Type Alias*: `(bevy_render::SetItemPipeline, SetSpriteViewBindGroup<0>, SetSpriteTextureBindGroup<1>, DrawSpriteBatch)`

[`RenderCommand`] for sprite rendering.



## bevy_sprite_render::render::DrawSpriteBatch

*Struct*

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, view: ROQueryItem<'w, <Self as >::ViewQuery>, _entity: Option<()>, (sprite_meta, batches): SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_sprite_render::render::ExtractedSlice

*Struct*

**Fields:**
- `offset: bevy_math::Vec2`
- `rect: bevy_math::Rect`
- `size: bevy_math::Vec2`



## bevy_sprite_render::render::ExtractedSlices

*Struct*

**Fields:**
- `slices: Vec<ExtractedSlice>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::render::ExtractedSprite

*Struct*

**Fields:**
- `main_entity: Entity`
- `render_entity: Entity`
- `transform: bevy_transform::components::GlobalTransform`
- `color: bevy_color::LinearRgba`
- `image_handle_id: bevy_asset::AssetId<bevy_image::Image>` - Change the on-screen size of the sprite
- `flip_y: bool`
- `kind: ExtractedSpriteKind`



## bevy_sprite_render::render::ExtractedSpriteKind

*Enum*

**Variants:**
- `Single{ custom_size: bevy_math::Vec2 }` - A single sprite with a custom size
- `Slices{ indices: core::ops::Range<usize> }` - Indexes into the list of [`ExtractedSlice`]s stored in the [`ExtractedSlices`] resource



## bevy_sprite_render::render::ExtractedSprites

*Struct*

**Fields:**
- `sprites: Vec<ExtractedSprite>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::render::ImageBindGroups

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::render::SetSpriteTextureBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, view: ROQueryItem<'w, <Self as >::ViewQuery>, _entity: Option<()>, (image_bind_groups, batches): SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_sprite_render::render::SetSpriteViewBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, (view_uniform, sprite_view_bind_group): ROQueryItem<'w, <Self as >::ViewQuery>, _entity: Option<()>, _param: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_sprite_render::render::SpriteAssetEvents

*Struct*

**Fields:**
- `images: Vec<bevy_asset::AssetEvent<bevy_image::Image>>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::render::SpriteBatch

*Struct*

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_sprite_render::render::SpriteBatches

*Struct*

**Tuple Struct**: `()`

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



## bevy_sprite_render::render::SpriteMeta

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::render::SpritePipeline

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`



## bevy_sprite_render::render::SpritePipelineKey

*Struct*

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
- `fn iter(self: &Self) -> $crate::iter::Iter<SpritePipelineKey>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<SpritePipelineKey>` - Yield a set of contained named flags values.
- `fn from_msaa_samples(msaa_samples: u32) -> Self`
- `fn msaa_samples(self: &Self) -> u32`
- `fn from_target_format(format: TextureFormat) -> Self` - Create a pipeline key from the view's color target format.
- `fn target_format(self: &Self) -> TextureFormat` - Color target format of the main pass for this pipeline key.
- `fn from_compositing_space(space: Option<CompositingSpace>) -> Self` - Key bits for a view's resolved [`CompositingSpace`].

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> SpritePipelineKey`
  - `fn all_named() -> SpritePipelineKey`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: SpritePipelineKey) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.



## bevy_sprite_render::render::SpriteViewBindGroup

*Struct*

**Fields:**
- `value: BindGroup`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_sprite_render::render::extract_sprite_events

*Function*

```rust
fn extract_sprite_events(events: ResMut<SpriteAssetEvents>, image_events: bevy_render::Extract<MessageReader<bevy_asset::AssetEvent<bevy_image::Image>>>)
```



## bevy_sprite_render::render::init_sprite_pipeline

*Function*

```rust
fn init_sprite_pipeline(commands: Commands, asset_server: Res<bevy_asset::AssetServer>)
```



## bevy_sprite_render::render::prepare_sprite_image_bind_groups

*Function*

```rust
fn prepare_sprite_image_bind_groups(render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, pipeline_cache: Res<PipelineCache>, sprite_meta: ResMut<SpriteMeta>, sprite_pipeline: Res<SpritePipeline>, image_bind_groups: ResMut<ImageBindGroups>, gpu_images: Res<bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>>, extracted_sprites: Res<ExtractedSprites>, extracted_slices: Res<ExtractedSlices>, phases: ResMut<bevy_render::ViewSortedRenderPhases<bevy_core_pipeline::Transparent2d>>, events: Res<SpriteAssetEvents>, batches: ResMut<SpriteBatches>)
```



## bevy_sprite_render::render::prepare_sprite_view_bind_groups

*Function*

```rust
fn prepare_sprite_view_bind_groups(commands: Commands, render_device: Res<bevy_render::RenderDevice>, pipeline_cache: Res<PipelineCache>, sprite_pipeline: Res<SpritePipeline>, view_uniforms: Res<bevy_render::ViewUniforms>, views: Query<(Entity, &bevy_core_pipeline::Tonemapping), With<bevy_render::ExtractedView>>, tonemapping_luts: Res<bevy_core_pipeline::TonemappingLuts>, images: Res<bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>>, fallback_image: Res<bevy_render::FallbackImage>)
```



## bevy_sprite_render::render::queue_sprites

*Function*

```rust
fn queue_sprites(view_entities: Local<fixedbitset::FixedBitSet>, draw_functions: Res<bevy_render::DrawFunctions<bevy_core_pipeline::Transparent2d>>, sprite_pipeline: Res<SpritePipeline>, pipelines: ResMut<SpecializedRenderPipelines<SpritePipeline>>, pipeline_cache: Res<PipelineCache>, extracted_sprites: Res<ExtractedSprites>, transparent_render_phases: ResMut<bevy_render::ViewSortedRenderPhases<bevy_core_pipeline::Transparent2d>>, cameras: Query<(&bevy_render::RenderVisibleEntities, &bevy_render::camera::ExtractedCamera, &bevy_render::ExtractedView, &bevy_render::Msaa, Option<&bevy_core_pipeline::Tonemapping>, Option<&bevy_core_pipeline::DebandDither>, Option<&bevy_render::ResolvedCompositingSpace>)>)
```



