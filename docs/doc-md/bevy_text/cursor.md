**bevy_text > cursor**

# Module: cursor

## Contents

**Structs**

- [`TextCursorStyle`](#textcursorstyle) - Controls text cursor appearance.

---

## bevy_text::cursor::TextCursorStyle

*Struct*

Controls text cursor appearance.

When this component on the same entity as an [`EditableText`](`crate::EditableText`) ,
and the [`UiRenderPlugin`](https://docs.rs/bevy/latest/bevy/ui_render/struct.UiRenderPlugin.html)
is active, a simple rectangle will be drawn for the cursor.
This is an optional component, to allow for stylistic cursors.

**Fields:**
- `color: bevy_color::Color` - Color of the cursor
- `selection_color: bevy_color::Color` - Background color of selected text
- `unfocused_selection_color: bevy_color::Color` - Background color of unfocused selected text
- `selected_text_color: Option<bevy_color::Color>` - If some, overrides the color of selected text
- `selection_radius: f32` - Corner radius of selection highlight rectangles, normalized relative to the selection height.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



