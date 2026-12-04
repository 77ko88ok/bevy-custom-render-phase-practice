**bevy_ui_render > box_shadow**

# Module: box_shadow

## Contents

**Structs**

- [`BoxShadowMeta`](#boxshadowmeta) - Contains the vertices and bind groups to be sent to the GPU
- [`BoxShadowPipeline`](#boxshadowpipeline)
- [`BoxShadowPipelineKey`](#boxshadowpipelinekey)
- [`BoxShadowPlugin`](#boxshadowplugin) - A plugin that enables the rendering of box shadows.
- [`DrawBoxShadow`](#drawboxshadow)
- [`ExtractedBoxShadow`](#extractedboxshadow) - Description of a shadow to be sorted and queued for rendering
- [`ExtractedBoxShadows`](#extractedboxshadows) - List of extracted shadows to be sorted and queued for rendering
- [`SetBoxShadowViewBindGroup`](#setboxshadowviewbindgroup)
- [`UiShadowsBatch`](#uishadowsbatch)

**Functions**

- [`extract_shadows`](#extract_shadows)
- [`init_box_shadow_pipeline`](#init_box_shadow_pipeline)
- [`prepare_shadows`](#prepare_shadows)
- [`queue_shadows`](#queue_shadows)

**Type Aliases**

- [`DrawBoxShadows`](#drawboxshadows)

---

## bevy_ui_render::box_shadow::BoxShadowMeta

*Struct*

Contains the vertices and bind groups to be sent to the GPU

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::box_shadow::BoxShadowPipeline

*Struct*

**Fields:**
- `view_layout: BindGroupLayoutDescriptor`
- `shader: Handle<bevy_shader::Shader>`

**Traits:** Resource

**Trait Implementations:**

- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::box_shadow::BoxShadowPipelineKey

*Struct*

**Fields:**
- `target_format: TextureFormat`
- `samples: u32` - Number of samples, a higher value results in better quality shadows.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ui_render::box_shadow::BoxShadowPlugin

*Struct*

A plugin that enables the rendering of box shadows.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_ui_render::box_shadow::DrawBoxShadow

*Struct*

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), batch: Option<&'w UiShadowsBatch>, ui_meta: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::box_shadow::DrawBoxShadows

*Type Alias*: `(SetItemPipeline, SetBoxShadowViewBindGroup<0>, DrawBoxShadow)`



## bevy_ui_render::box_shadow::ExtractedBoxShadow

*Struct*

Description of a shadow to be sorted and queued for rendering

**Fields:**
- `stack_index: u32`
- `transform: bevy_math::Affine2`
- `bounds: bevy_math::Vec2`
- `clip: Option<bevy_ui::CalculatedClip>`
- `color: bevy_color::LinearRgba`
- `radius: bevy_ui::ResolvedBorderRadius`
- `blur_radius: f32`
- `size: bevy_math::Vec2`



## bevy_ui_render::box_shadow::ExtractedBoxShadows

*Struct*

List of extracted shadows to be sorted and queued for rendering

**Fields:**
- `box_shadows: bevy_render::sync_world::MainEntityHashMap<(Entity, bevy_ecs::entity::EntityIndexMap<ExtractedBoxShadow>)>` - The list of box shadows grouped by their main-world entity, along with

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::box_shadow::SetBoxShadowViewBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, view_uniform: &'w ViewUniformOffset, _entity: Option<()>, ui_meta: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::box_shadow::UiShadowsBatch

*Struct*

**Fields:**
- `range: core::ops::Range<u32>`
- `camera: Entity`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::box_shadow::extract_shadows

*Function*

```rust
fn extract_shadows(commands: Commands, extracted_box_shadows: ResMut<ExtractedBoxShadows>, box_shadow_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, &bevy_ui::BoxShadow, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_ui::ComputedUiRenderTargetInfo), Or<(Changed<bevy_ui::ComputedNode>, Changed<bevy_ui::ComputedStackIndex>, Changed<bevy_ui::UiGlobalTransform>, Changed<bevy_camera::visibility::InheritedVisibility>, Changed<bevy_ui::BoxShadow>, Changed<bevy_ui::CalculatedClip>, Changed<bevy_ui::ComputedUiTargetCamera>, Changed<bevy_ui::ComputedUiRenderTargetInfo>)>>>, unfiltered_box_shadow_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, &bevy_ui::BoxShadow, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_ui::ComputedUiRenderTargetInfo)>>, camera_map: bevy_render::Extract<crate::UiCameraMap>, (removed_computed_node_query, removed_computed_stack_index_query, removed_ui_global_transform_query, removed_inherited_visibility_query, removed_box_shadow_query, removed_calculated_clip_query, removed_computed_ui_target_camera_query, removed_computed_ui_render_target_info_query): (bevy_render::Extract<RemovedComponents<bevy_ui::ComputedNode>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedStackIndex>>, bevy_render::Extract<RemovedComponents<bevy_ui::UiGlobalTransform>>, bevy_render::Extract<RemovedComponents<bevy_camera::visibility::InheritedVisibility>>, bevy_render::Extract<RemovedComponents<bevy_ui::BoxShadow>>, bevy_render::Extract<RemovedComponents<bevy_ui::CalculatedClip>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedUiTargetCamera>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedUiRenderTargetInfo>>), nodes_processed_this_frame: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_ui_render::box_shadow::init_box_shadow_pipeline

*Function*

```rust
fn init_box_shadow_pipeline(commands: Commands, asset_server: Res<AssetServer>)
```



## bevy_ui_render::box_shadow::prepare_shadows

*Function*

```rust
fn prepare_shadows(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, pipeline_cache: Res<PipelineCache>, ui_meta: ResMut<BoxShadowMeta>, extracted_shadows: Res<ExtractedBoxShadows>, view_uniforms: Res<ViewUniforms>, box_shadow_pipeline: Res<BoxShadowPipeline>, phases: ResMut<ViewSortedRenderPhases<crate::TransparentUi>>, previous_len: Local<usize>)
```



## bevy_ui_render::box_shadow::queue_shadows

*Function*

```rust
fn queue_shadows(extracted_box_shadows: ResMut<ExtractedBoxShadows>, box_shadow_pipeline: Res<BoxShadowPipeline>, pipelines: ResMut<SpecializedRenderPipelines<BoxShadowPipeline>>, transparent_render_phases: ResMut<ViewSortedRenderPhases<crate::TransparentUi>>, render_views: Query<(&super::UiCameraView, Option<&crate::BoxShadowSamples>), With<ExtractedView>>, camera_views: Query<&ExtractedView>, pipeline_cache: Res<PipelineCache>, draw_functions: Res<DrawFunctions<crate::TransparentUi>>)
```



