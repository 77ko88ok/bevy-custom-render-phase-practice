**bevy_ui > widget > text_input_layout**

# Module: widget::text_input_layout

## Contents

**Structs**

- [`EditableTextContentSizeState`](#editabletextcontentsizestate) - Cached inputs that determine an editable text node's intrinsic size.

**Functions**

- [`sync_editable_text_viewports`](#sync_editable_text_viewports) - Syncs each [`EditableText`]'s viewport size with their `ComputedNode`'s content size before text edits are applied.
- [`update_editable_text_content_size`](#update_editable_text_content_size) - If `visible_lines` or `visible_width` are `Some`, sets a `ContentSize` that determines:
- [`update_editable_text_layout`](#update_editable_text_layout) - Refreshes the [`EditableText`]'s layout if stale and then writes it
- [`update_editable_text_styles`](#update_editable_text_styles) - Syncs each [`EditableText`] entity's [`PlainEditor`](parley::PlainEditor)

---

## bevy_ui::widget::text_input_layout::EditableTextContentSizeState

*Struct*

Cached inputs that determine an editable text node's intrinsic size.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui::widget::text_input_layout::sync_editable_text_viewports

*Function*

Syncs each [`EditableText`]'s viewport size with their `ComputedNode`'s content size before text edits are applied.

```rust
fn sync_editable_text_viewports(query: bevy_ecs::Query<(& mut bevy_text::EditableText, &crate::ComputedNode)>)
```



## bevy_ui::widget::text_input_layout::update_editable_text_content_size

*Function*

If `visible_lines` or `visible_width` are `Some`, sets a `ContentSize` that determines:
- node height as `line_height * visible_lines`, using the resolved font line height.
- node width as `advance('0') * visible_width`, where `advance('0')` is looked up from font metrics.

```rust
fn update_editable_text_content_size(text_input_query: bevy_ecs::Query<(&bevy_text::EditableText, bevy_ecs::world::Ref<bevy_text::TextFont>, bevy_ecs::world::Ref<bevy_text::LineHeight>, bevy_ecs::world::Ref<crate::ComputedUiRenderTargetInfo>, & mut crate::ContentSize, & mut EditableTextContentSizeState)>, fonts: bevy_ecs::Res<bevy_asset::Assets<bevy_text::Font>>, font_cx: bevy_ecs::ResMut<bevy_text::FontCx>, rem_size: bevy_ecs::Res<bevy_text::RemSize>)
```



## bevy_ui::widget::text_input_layout::update_editable_text_layout

*Function*

Refreshes the [`EditableText`]'s layout if stale and then writes it
it to [`TextLayoutInfo`] for rendering and picking.
Adds required glyphs to the texture atlas

```rust
fn update_editable_text_layout(font_cx: bevy_ecs::ResMut<bevy_text::FontCx>, layout_cx: bevy_ecs::ResMut<bevy_text::LayoutCx>, scale_cx: bevy_ecs::ResMut<bevy_text::ScaleCx>, font_atlas_set: bevy_ecs::ResMut<bevy_text::FontAtlasSet>, textures: bevy_ecs::ResMut<bevy_asset::Assets<Image>>, input_field_query: bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_text::TextFont, &bevy_text::TextLayout, bevy_ecs::world::Ref<bevy_text::FontHinting>, bevy_ecs::world::Ref<crate::ComputedUiRenderTargetInfo>, & mut bevy_text::EditableText, & mut bevy_text::TextLayoutInfo, & mut bevy_text::EditableTextGeneration)>, rem_size: bevy_ecs::Res<bevy_text::RemSize>, input_focus: Option<bevy_ecs::Res<bevy_input_focus::InputFocus>>, cursor_timer: bevy_ecs::Local<core::time::Duration>, previous_focus: bevy_ecs::Local<Option<bevy_ecs::entity::Entity>>, time: bevy_ecs::Res<bevy_time::Time<bevy_time::Real>>)
```



## bevy_ui::widget::text_input_layout::update_editable_text_styles

*Function*

Syncs each [`EditableText`] entity's [`PlainEditor`](parley::PlainEditor)
style properties to match its [`TextFont`], [`LineHeight`], and [`TextLayout`] components.

```rust
fn update_editable_text_styles(fonts: bevy_ecs::Res<bevy_asset::Assets<bevy_text::Font>>, editable_text_query: bevy_ecs::Query<(& mut bevy_text::EditableText, bevy_ecs::world::Ref<bevy_text::TextFont>, bevy_ecs::world::Ref<bevy_text::LineHeight>, bevy_ecs::world::Ref<crate::ComputedUiRenderTargetInfo>, bevy_ecs::world::Ref<bevy_text::TextLayout>)>, rem_size: bevy_ecs::Res<bevy_text::RemSize>)
```



