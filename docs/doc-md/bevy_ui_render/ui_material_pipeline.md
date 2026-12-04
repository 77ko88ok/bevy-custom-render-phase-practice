**bevy_ui_render > ui_material_pipeline**

# Module: ui_material_pipeline

## Contents

**Structs**

- [`DrawUiMaterialNode`](#drawuimaterialnode)
- [`ExtractedUiMaterialNode`](#extracteduimaterialnode)
- [`ExtractedUiMaterialNodes`](#extracteduimaterialnodes) - A render-world resource that stores all material nodes in the scene.
- [`PreparedUiMaterial`](#prepareduimaterial)
- [`SetMatUiViewBindGroup`](#setmatuiviewbindgroup)
- [`SetUiMaterialBindGroup`](#setuimaterialbindgroup)
- [`UiMaterialBatch`](#uimaterialbatch)
- [`UiMaterialMeta`](#uimaterialmeta)
- [`UiMaterialPipeline`](#uimaterialpipeline) - Render pipeline data for a given [`UiMaterial`]
- [`UiMaterialPlugin`](#uimaterialplugin) - Adds the necessary ECS resources and render logic to enable rendering entities using the given
- [`UiMaterialVertex`](#uimaterialvertex)

**Functions**

- [`extract_ui_material_nodes`](#extract_ui_material_nodes)
- [`init_ui_material_pipeline`](#init_ui_material_pipeline)
- [`prepare_uimaterial_nodes`](#prepare_uimaterial_nodes)
- [`queue_ui_material_nodes`](#queue_ui_material_nodes)

**Type Aliases**

- [`DrawUiMaterial`](#drawuimaterial)

---

## bevy_ui_render::ui_material_pipeline::DrawUiMaterial

*Type Alias*: `(SetItemPipeline, SetMatUiViewBindGroup<M, 0>, SetUiMaterialBindGroup<M, 1>, DrawUiMaterialNode<M>)`



## bevy_ui_render::ui_material_pipeline::DrawUiMaterialNode

*Struct*

**Generic Parameters:**
- M

**Tuple Struct**: `()`

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), batch: Option<&'w UiMaterialBatch<M>>, ui_meta: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::ui_material_pipeline::ExtractedUiMaterialNode

*Struct*

**Generic Parameters:**
- M

**Fields:**
- `stack_index: u32`
- `transform: bevy_math::Affine2`
- `rect: bevy_math::Rect`
- `border: bevy_sprite::BorderRect`
- `border_radius: [[f32; 4]; 2]`
- `material: AssetId<M>`
- `clip: Option<bevy_ui::CalculatedClip>`



## bevy_ui_render::ui_material_pipeline::ExtractedUiMaterialNodes

*Struct*

A render-world resource that stores all material nodes in the scene.

**Generic Parameters:**
- M

**Fields:**
- `uinodes: bevy_render::sync_world::MainEntityHashMap<(Entity, bevy_ecs::entity::EntityIndexMap<ExtractedUiMaterialNode<M>>)>` - The list of material nodes grouped by their main-world entity, along with

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::ui_material_pipeline::PreparedUiMaterial

*Struct*

**Generic Parameters:**
- T

**Fields:**
- `bindings: BindingResources`
- `bind_group: BindGroup`
- `key: <T as >::Data`

**Trait Implementations:**

- **RenderAsset**
  - `fn prepare_asset(material: <Self as >::SourceAsset, _: AssetId<<Self as >::SourceAsset>, (render_device, pipeline_cache, fallback_buffer, shader_buffer_assets, pipeline, material_param): & mut SystemParamItem<<Self as >::Param>, _: Option<&Self>) -> Result<Self, PrepareAssetError<<Self as >::SourceAsset>>`



## bevy_ui_render::ui_material_pipeline::SetMatUiViewBindGroup

*Struct*

**Generic Parameters:**
- M
- const I

**Tuple Struct**: `()`

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, view_uniform: &'w ViewUniformOffset, _entity: Option<()>, ui_meta: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::ui_material_pipeline::SetUiMaterialBindGroup

*Struct*

**Generic Parameters:**
- M
- const I

**Tuple Struct**: `()`

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), material_handle: Option<ROQueryItem<<Self as >::ItemQuery>>, materials: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::ui_material_pipeline::UiMaterialBatch

*Struct*

**Generic Parameters:**
- M

**Fields:**
- `range: core::ops::Range<u32>` - The range of vertices inside the [`UiMaterialMeta`]
- `material: AssetId<M>`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::ui_material_pipeline::UiMaterialMeta

*Struct*

**Generic Parameters:**
- M

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::ui_material_pipeline::UiMaterialPipeline

*Struct*

Render pipeline data for a given [`UiMaterial`]

**Generic Parameters:**
- M

**Fields:**
- `ui_layout: BindGroupLayoutDescriptor`
- `view_layout: BindGroupLayoutDescriptor`
- `vertex_shader: Handle<bevy_shader::Shader>`
- `fragment_shader: Handle<bevy_shader::Shader>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`



## bevy_ui_render::ui_material_pipeline::UiMaterialPlugin

*Struct*

Adds the necessary ECS resources and render logic to enable rendering entities using the given
[`UiMaterial`] asset type (which includes [`UiMaterial`] types).

**Generic Parameters:**
- M

**Tuple Struct**: `()`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::ui_material_pipeline::UiMaterialVertex

*Struct*

**Fields:**
- `position: [f32; 3]`
- `uv: [f32; 2]`
- `size: [f32; 2]`
- `border: [f32; 4]`
- `radius: [[f32; 4]; 2]`

**Traits:** Zeroable, Copy, Pod

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ui_render::ui_material_pipeline::extract_ui_material_nodes

*Function*

```rust
fn extract_ui_material_nodes<M>(commands: Commands, extracted_uinodes: ResMut<ExtractedUiMaterialNodes<M>>, materials: bevy_render::Extract<Res<Assets<M>>>, uinode_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &crate::ui_material::MaterialNode<M>, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera), Or<(Changed<bevy_ui::ComputedNode>, Changed<bevy_ui::ComputedStackIndex>, Changed<bevy_ui::UiGlobalTransform>, Changed<crate::ui_material::MaterialNode<M>>, Changed<bevy_camera::visibility::InheritedVisibility>, Changed<bevy_ui::CalculatedClip>, Changed<bevy_ui::ComputedUiTargetCamera>)>>>, unfiltered_uinode_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &crate::ui_material::MaterialNode<M>, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera)>>, camera_map: bevy_render::Extract<UiCameraMap>, (removed_computed_node_query, removed_computed_stack_index_query, removed_ui_global_transform_query, removed_material_node_query, removed_inherited_visibility_query, removed_calculated_clip_query, removed_computed_ui_target_camera_query): (bevy_render::Extract<RemovedComponents<bevy_ui::ComputedNode>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedStackIndex>>, bevy_render::Extract<RemovedComponents<bevy_ui::UiGlobalTransform>>, bevy_render::Extract<RemovedComponents<crate::ui_material::MaterialNode<M>>>, bevy_render::Extract<RemovedComponents<bevy_camera::visibility::InheritedVisibility>>, bevy_render::Extract<RemovedComponents<bevy_ui::CalculatedClip>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedUiTargetCamera>>), nodes_to_reextract_next_frame: Local<bevy_render::sync_world::MainEntityHashSet>, nodes_processed_this_frame: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_ui_render::ui_material_pipeline::init_ui_material_pipeline

*Function*

```rust
fn init_ui_material_pipeline<M>(commands: Commands, asset_server: Res<AssetServer>, render_device: Res<bevy_render::RenderDevice>)
```



## bevy_ui_render::ui_material_pipeline::prepare_uimaterial_nodes

*Function*

```rust
fn prepare_uimaterial_nodes<M>(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, pipeline_cache: Res<PipelineCache>, ui_meta: ResMut<UiMaterialMeta<M>>, extracted_uinodes: Res<ExtractedUiMaterialNodes<M>>, view_uniforms: Res<ViewUniforms>, globals_buffer: Res<bevy_render::GlobalsBuffer>, ui_material_pipeline: Res<UiMaterialPipeline<M>>, phases: ResMut<ViewSortedRenderPhases<TransparentUi>>, previous_len: Local<usize>)
```



## bevy_ui_render::ui_material_pipeline::queue_ui_material_nodes

*Function*

```rust
fn queue_ui_material_nodes<M>(extracted_uinodes: Res<ExtractedUiMaterialNodes<M>>, draw_functions: Res<DrawFunctions<TransparentUi>>, ui_material_pipeline: Res<UiMaterialPipeline<M>>, pipelines: ResMut<SpecializedRenderPipelines<UiMaterialPipeline<M>>>, pipeline_cache: Res<PipelineCache>, render_materials: Res<bevy_render::RenderAssets<PreparedUiMaterial<M>>>, transparent_render_phases: ResMut<ViewSortedRenderPhases<TransparentUi>>, render_views: Query<&UiCameraView, bevy_ecs::With<ExtractedView>>, camera_views: Query<&ExtractedView>)
```



