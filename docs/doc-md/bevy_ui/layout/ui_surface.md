**bevy_ui > layout > ui_surface**

# Module: layout::ui_surface

## Contents

**Structs**

- [`LayoutNode`](#layoutnode)
- [`UiSurface`](#uisurface)

**Enums**

- [`UiSurfaceError`](#uisurfaceerror)

**Functions**

- [`get_text_buffer`](#get_text_buffer)

---

## bevy_ui::layout::ui_surface::LayoutNode

*Struct*

**Fields:**
- `viewport_id: Option<taffy::NodeId>`
- `id: taffy::NodeId`

**Methods:**

- `fn is_root(self: &Self) -> bool` - Returns true if this is a root node.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: NodeId) -> Self`



## bevy_ui::layout::ui_surface::UiSurface

*Struct*

**Fields:**
- `root_entity_to_viewport_node: bevy_ecs::EntityHashMap<taffy::NodeId>`

**Methods:**

- `fn upsert_node(self: & mut Self, layout_context: &LayoutContext, entity: Entity, node: &Node, new_node_context: Option<NodeMeasure>)` - Retrieves the Taffy node associated with the given UI node entity and updates its style.
- `fn update_node_context(self: & mut Self, entity: Entity, context: NodeMeasure) -> Option<()>` - Update the `MeasureFunc` of the taffy node corresponding to the given [`Entity`] if the node exists.
- `fn update_children<impl Iterator<Item = Entity>>(self: & mut Self, entity: Entity, children: impl Trait)` - Update the children of the taffy node corresponding to the given [`Entity`].
- `fn try_remove_children(self: & mut Self, entity: Entity)` - Removes children from the entity's taffy node if it exists. Does nothing otherwise.
- `fn try_remove_node_context(self: & mut Self, entity: Entity)` - Removes the measure from the entity's taffy node if it exists. Does nothing otherwise.
- `fn get_or_insert_taffy_viewport_node(self: & mut Self, ui_root_entity: Entity) -> NodeId` - Gets or inserts an implicit taffy viewport node corresponding to the given UI root entity
- `fn compute_layout<'a>(self: & mut Self, ui_root_entity: Entity, render_target_resolution: UVec2, buffer_query: &'a  mut bevy_ecs::prelude::Query<& mut bevy_text::ComputedTextBlock>, font_system: &'a  mut FontCx)` - Compute the layout for the given implicit taffy viewport node
- `fn remove_entities<impl IntoIterator<Item = Entity>>(self: & mut Self, entities: impl Trait)` - Removes each entity from the internal map and then removes their associated nodes from taffy
- `fn get_layout(self: & mut Self, entity: Entity, use_rounding: bool) -> Result<(taffy::Layout, Vec2), UiSurfaceError>` - Get the layout geometry for the taffy node corresponding to the UI node [`Entity`].
- `fn child_count(self: &Self, entity: Entity) -> Result<usize, UiSurfaceError>` - Returns the number of children belonging to the entity's associated taffy node.
- `fn total_count(self: &Self) -> usize` - Returns the number of nodes in the taffy tree, including viewport nodes.
- `fn root_count(self: &Self) -> usize` - Returns the number of root taffy nodes.
- `fn count(self: &Self) -> usize` - Returns the number of taffy nodes with an associated entity.
- `fn is_node(self: &Self, entity: Entity) -> bool` - Returns true if the Entity has a corresponding taffy node.
- `fn is_root(self: &Self, entity: Entity) -> bool` - Returns true if the Entity is a root node in `UiSurface`.
- `fn get(self: &Self, entity: Entity) -> Option<LayoutNode>` - Returns the `LayoutNode` corresponding to the given Entity, if any.
- `fn get_style(self: &Self, entity: Entity) -> Result<&Style, UiSurfaceError>` - Returns the Taffy `Style` for the given entity.
- `fn parent(self: &Self, entity: Entity) -> Option<NodeId>` - Returns the `NodeId` of the parent of `Entity`, if any.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## bevy_ui::layout::ui_surface::UiSurfaceError

*Enum*

**Variants:**
- `NoAssociatedTaffyNode`
- `TaffyError(taffy::tree::TaffyError)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_ui::layout::ui_surface::get_text_buffer

*Function*

```rust
fn get_text_buffer<'a>(needs_buffer: bool, ctx: & mut crate::NodeMeasure, query: &'a  mut bevy_ecs::prelude::Query<& mut bevy_text::ComputedTextBlock>) -> Option<&'a  mut bevy_text::ComputedTextBlock>
```



