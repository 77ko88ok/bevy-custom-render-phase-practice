**bevy_ui_render > render_pass**

# Module: render_pass

## Contents

**Structs**

- [`DrawUiNode`](#drawuinode)
- [`SetUiTextureBindGroup`](#setuitexturebindgroup)
- [`SetUiViewBindGroup`](#setuiviewbindgroup)
- [`TransparentUi`](#transparentui)

**Functions**

- [`ui_pass`](#ui_pass)

**Type Aliases**

- [`DrawUi`](#drawui)

---

## bevy_ui_render::render_pass::DrawUi

*Type Alias*: `(SetItemPipeline, SetUiViewBindGroup<0>, SetUiTextureBindGroup<1>, DrawUiNode)`



## bevy_ui_render::render_pass::DrawUiNode

*Struct*

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), batch: Option<&'w UiBatch>, ui_meta: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::render_pass::SetUiTextureBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), batch: Option<&'w UiBatch>, image_bind_groups: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::render_pass::SetUiViewBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, view_uniform: &'w ViewUniformOffset, _entity: Option<()>, ui_meta: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_ui_render::render_pass::TransparentUi

*Struct*

**Fields:**
- `sort_key: bevy_math::FloatOrd`
- `entity: (Entity, bevy_render::sync_world::MainEntity)`
- `pipeline: bevy_render::CachedRenderPipelineId`
- `draw_function: DrawFunctionId`
- `batch_range: core::ops::Range<u32>`
- `extra_index: PhaseItemExtraIndex`
- `indexed: bool`

**Trait Implementations:**

- **PhaseItem**
  - `fn entity(self: &Self) -> Entity`
  - `fn main_entity(self: &Self) -> MainEntity`
  - `fn draw_function(self: &Self) -> DrawFunctionId`
  - `fn batch_range(self: &Self) -> &Range<u32>`
  - `fn batch_range_mut(self: & mut Self) -> & mut Range<u32>`
  - `fn extra_index(self: &Self) -> PhaseItemExtraIndex`
  - `fn batch_range_and_extra_index_mut(self: & mut Self) -> (& mut Range<u32>, & mut PhaseItemExtraIndex)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **CachedRenderPipelinePhaseItem**
  - `fn cached_pipeline(self: &Self) -> CachedRenderPipelineId`
- **SortedPhaseItem**
  - `fn sort_key(self: &Self) -> <Self as >::SortKey`
  - `fn sort(items: & mut IndexMap<(Entity, MainEntity), TransparentUi, EntityHash>)`
  - `fn recalculate_sort_keys(_: & mut IndexMap<(Entity, MainEntity), Self, EntityHash>, _: &ExtractedView)`
  - `fn indexed(self: &Self) -> bool`



## bevy_ui_render::render_pass::ui_pass

*Function*

```rust
fn ui_pass(world: &World, view: bevy_render::ViewQuery<&crate::UiCameraView>, ui_view_query: Query<(&ExtractedView, &super::UiViewTarget)>, ui_view_target_query: Query<(&ViewTarget, &bevy_render::camera::ExtractedCamera)>, transparent_render_phases: Res<ViewSortedRenderPhases<TransparentUi>>, ctx: bevy_render::RenderContext)
```



