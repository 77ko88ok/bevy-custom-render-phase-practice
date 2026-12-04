**bevy_ui_render > ui_texture_slice_pipeline**

# Module: ui_texture_slice_pipeline

## Contents

**Structs**

- [`DrawSlicer`](#drawslicer)
- [`ExtractedUiTextureSlice`](#extracteduitextureslice)
- [`ExtractedUiTextureSlices`](#extracteduitextureslices) - A render-world resource that stores all texture slices in the scene.
- [`SetSlicerTextureBindGroup`](#setslicertexturebindgroup)
- [`SetSlicerViewBindGroup`](#setslicerviewbindgroup)
- [`UiTextureSliceImageBindGroups`](#uitexturesliceimagebindgroups)
- [`UiTextureSliceMeta`](#uitextureslicemeta)
- [`UiTextureSlicePipeline`](#uitextureslicepipeline)
- [`UiTextureSlicePipelineKey`](#uitextureslicepipelinekey)
- [`UiTextureSlicerBatch`](#uitextureslicerbatch)
- [`UiTextureSlicerPlugin`](#uitextureslicerplugin)

**Functions**

- [`extract_ui_texture_slices`](#extract_ui_texture_slices)
- [`init_ui_texture_slice_pipeline`](#init_ui_texture_slice_pipeline)
- [`prepare_ui_slices`](#prepare_ui_slices)
- [`queue_ui_slices`](#queue_ui_slices)

**Type Aliases**

- [`DrawUiTextureSlices`](#drawuitextureslices)

---

## bevy_ui_render::ui_texture_slice_pipeline::DrawSlicer

*Struct*

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), batch: Option<&'w UiTextureSlicerBatch>, ui_meta: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::ui_texture_slice_pipeline::DrawUiTextureSlices

*Type Alias*: `(SetItemPipeline, SetSlicerViewBindGroup<0>, SetSlicerTextureBindGroup<1>, DrawSlicer)`



## bevy_ui_render::ui_texture_slice_pipeline::ExtractedUiTextureSlice

*Struct*

**Fields:**
- `stack_index: u32`
- `transform: bevy_math::Affine2`
- `rect: bevy_math::Rect`
- `atlas_rect: Option<bevy_math::Rect>`
- `image: AssetId<Image>`
- `clip: Option<bevy_ui::CalculatedClip>`
- `color: bevy_color::LinearRgba`
- `image_scale_mode: bevy_sprite::SpriteImageMode`
- `flip_x: bool`
- `flip_y: bool`
- `inverse_scale_factor: f32`



## bevy_ui_render::ui_texture_slice_pipeline::ExtractedUiTextureSlices

*Struct*

A render-world resource that stores all texture slices in the scene.

**Fields:**
- `slices: bevy_render::sync_world::MainEntityHashMap<(Entity, bevy_ecs::entity::EntityIndexMap<ExtractedUiTextureSlice>)>` - The list of texture slices grouped by their main-world entity, along with

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::ui_texture_slice_pipeline::SetSlicerTextureBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), batch: Option<&'w UiTextureSlicerBatch>, image_bind_groups: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::ui_texture_slice_pipeline::SetSlicerViewBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, view_uniform: &'w ViewUniformOffset, _entity: Option<()>, ui_meta: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::ui_texture_slice_pipeline::UiTextureSliceImageBindGroups

*Struct*

**Fields:**
- `values: bevy_platform::collections::HashMap<AssetId<Image>, BindGroup>`

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::ui_texture_slice_pipeline::UiTextureSliceMeta

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::ui_texture_slice_pipeline::UiTextureSlicePipeline

*Struct*

**Fields:**
- `view_layout: BindGroupLayoutDescriptor`
- `image_layout: BindGroupLayoutDescriptor`
- `shader: Handle<bevy_shader::Shader>`

**Traits:** Resource

**Trait Implementations:**

- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::ui_texture_slice_pipeline::UiTextureSlicePipelineKey

*Struct*

**Fields:**
- `target_format: TextureFormat`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ui_render::ui_texture_slice_pipeline::UiTextureSlicerBatch

*Struct*

**Fields:**
- `range: core::ops::Range<u32>`
- `image: AssetId<Image>`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::ui_texture_slice_pipeline::UiTextureSlicerPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_ui_render::ui_texture_slice_pipeline::extract_ui_texture_slices

*Function*

```rust
fn extract_ui_texture_slices(commands: Commands, extracted_ui_slicers: ResMut<ExtractedUiTextureSlices>, texture_atlases: bevy_render::Extract<Res<Assets<TextureAtlasLayout>>>, slicers_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_ui::widget::ImageNode), Or<(Changed<bevy_ui::ComputedNode>, Changed<bevy_ui::ComputedStackIndex>, Changed<bevy_ui::UiGlobalTransform>, Changed<bevy_camera::visibility::InheritedVisibility>, Changed<bevy_ui::CalculatedClip>, Changed<bevy_ui::ComputedUiTargetCamera>, Changed<bevy_ui::widget::ImageNode>, Changed<bevy_ui::widget::ImageNodeSize>)>>>, unfiltered_slicers_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_ui::widget::ImageNode)>>, camera_map: bevy_render::Extract<UiCameraMap>, (removed_computed_node_query, removed_computed_stack_index_query, removed_ui_global_transform_query, removed_inherited_visibility_query, removed_calculated_clip_query, removed_computed_ui_target_camera_query, removed_image_node_query): (bevy_render::Extract<RemovedComponents<bevy_ui::ComputedNode>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedStackIndex>>, bevy_render::Extract<RemovedComponents<bevy_ui::UiGlobalTransform>>, bevy_render::Extract<RemovedComponents<bevy_camera::visibility::InheritedVisibility>>, bevy_render::Extract<RemovedComponents<bevy_ui::CalculatedClip>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedUiTargetCamera>>, bevy_render::Extract<RemovedComponents<bevy_ui::widget::ImageNode>>), nodes_processed_this_frame: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_ui_render::ui_texture_slice_pipeline::init_ui_texture_slice_pipeline

*Function*

```rust
fn init_ui_texture_slice_pipeline(commands: Commands, asset_server: Res<AssetServer>)
```



## bevy_ui_render::ui_texture_slice_pipeline::prepare_ui_slices

*Function*

```rust
fn prepare_ui_slices(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, pipeline_cache: Res<PipelineCache>, ui_meta: ResMut<UiTextureSliceMeta>, extracted_slices: Res<ExtractedUiTextureSlices>, view_uniforms: Res<ViewUniforms>, texture_slicer_pipeline: Res<UiTextureSlicePipeline>, image_bind_groups: ResMut<UiTextureSliceImageBindGroups>, gpu_images: Res<bevy_render::render_asset::RenderAssets<bevy_render::texture::GpuImage>>, phases: ResMut<ViewSortedRenderPhases<TransparentUi>>, events: Res<bevy_sprite_render::SpriteAssetEvents>, previous_len: Local<usize>)
```



## bevy_ui_render::ui_texture_slice_pipeline::queue_ui_slices

*Function*

```rust
fn queue_ui_slices(extracted_ui_slicers: ResMut<ExtractedUiTextureSlices>, ui_slicer_pipeline: Res<UiTextureSlicePipeline>, pipelines: ResMut<SpecializedRenderPipelines<UiTextureSlicePipeline>>, transparent_render_phases: ResMut<ViewSortedRenderPhases<TransparentUi>>, render_views: Query<&UiCameraView, With<ExtractedView>>, camera_views: Query<&ExtractedView>, pipeline_cache: Res<PipelineCache>, draw_functions: Res<DrawFunctions<TransparentUi>>)
```



