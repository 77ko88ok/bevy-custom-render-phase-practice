**bevy_ui > layout**

# Module: layout

## Contents

**Modules**

- [`debug`](#debug)
- [`ui_surface`](#ui_surface)

**Structs**

- [`LayoutContext`](#layoutcontext)

**Functions**

- [`sync_font_size_to_em_size`](#sync_font_size_to_em_size) - For any entity with a [`TextFont`], set [`EmSize`] to the font size resolved
- [`ui_layout_system`](#ui_layout_system) - Updates the UI's layout tree, computes the new layout geometry and then updates the sizes and transforms of all the UI nodes.

---

## bevy_ui::layout::LayoutContext

*Struct*

**Fields:**
- `scale_factor: f32`
- `physical_size: bevy_math::Vec2`
- `em_size: f32`
- `rem_size: f32`

**Methods:**


**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## Module: debug



## bevy_ui::layout::sync_font_size_to_em_size

*Function*

For any entity with a [`TextFont`], set [`EmSize`] to the font size resolved
into pixels when the `TextFont`, render target or `RemSize` changes. Nodes
without `TextFont` keep their `EmSize` intact. If `TextFont` is removed the
`EmSize` remains unchanged.

```rust
fn sync_font_size_to_em_size(em_size_query: bevy_ecs::Query<(& mut bevy_text::EmSize, bevy_ecs::world::Ref<bevy_text::TextFont>, bevy_ecs::world::Ref<crate::ComputedUiRenderTargetInfo>), bevy_ecs::With<crate::Node>>, rem_size: bevy_ecs::Res<bevy_text::RemSize>)
```



## bevy_ui::layout::ui_layout_system

*Function*

Updates the UI's layout tree, computes the new layout geometry and then updates the sizes and transforms of all the UI nodes.

```rust
fn ui_layout_system(ui_surface: bevy_ecs::ResMut<ui_surface::UiSurface>, ui_root_node_query: crate::UiRootNodes, fixed_nodes_query: bevy_ecs::Query<bevy_ecs::Entity, (bevy_ecs::With<crate::FixedNode>, bevy_ecs::With<bevy_ecs::ChildOf>)>, ui_children: crate::UiChildren, node_query: bevy_ecs::Query<(bevy_ecs::Entity, bevy_ecs::world::Ref<crate::Node>, bevy_ecs::world::Ref<bevy_text::EmSize>, & mut crate::ContentSize, bevy_ecs::world::Ref<crate::ComputedUiRenderTargetInfo>)>, added_node_query: bevy_ecs::Query<(), bevy_ecs::Added<crate::Node>>, added_fixed_node_query: bevy_ecs::Query<bevy_ecs::Entity, bevy_ecs::Added<crate::FixedNode>>, node_update_query: bevy_ecs::Query<(& mut crate::ComputedNode, &crate::UiTransform, & mut crate::UiGlobalTransform, &crate::Node, &bevy_text::EmSize, Option<&crate::LayoutConfig>, Option<&crate::Outline>, Option<&crate::ScrollPosition>, Option<&crate::IgnoreScroll>, bevy_ecs::Has<crate::FixedNode>)>, buffer_query: bevy_ecs::Query<& mut bevy_text::ComputedTextBlock>, font_system: bevy_ecs::ResMut<bevy_text::FontCx>, (removed_children, removed_nodes, removed_fixed_nodes): (bevy_ecs::lifecycle::RemovedComponents<bevy_ecs::Children>, bevy_ecs::lifecycle::RemovedComponents<crate::Node>, bevy_ecs::lifecycle::RemovedComponents<crate::FixedNode>), rem_size: bevy_ecs::Res<bevy_text::RemSize>)
```



## Module: ui_surface



