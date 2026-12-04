**bevy_text > pipeline**

# Module: pipeline

## Contents

**Structs**

- [`RunGeometry`](#rungeometry) - Geometry of a text run used to render text decorations like background colors, strikethrough, and underline.
- [`TextLayoutInfo`](#textlayoutinfo) - Render information for a corresponding text block.
- [`TextMeasureInfo`](#textmeasureinfo) - Size information for a corresponding [`ComputedTextBlock`] component.
- [`TextPipeline`](#textpipeline) - The `TextPipeline` is used to layout and render text blocks (see `Text`/`Text2d`).

**Enums**

- [`TextElement`](#textelement) - The collected data `TextPipeline` needs from a single entity to add it to a text layout.

---

## bevy_text::pipeline::RunGeometry

*Struct*

Geometry of a text run used to render text decorations like background colors, strikethrough, and underline.
A run in `bevy_text` is a contiguous sequence of glyphs on a line that share the same text attributes like font,
font size, and line height.

**Fields:**
- `section_index: u32` - The index of the text entity in [`ComputedTextBlock`] that this run belongs to.
- `bounds: bevy_math::Rect` - Bounding box around the text run.
- `strikethrough_y: f32` - Y position of the strikethrough in the text layout.
- `strikethrough_thickness: f32` - Strikethrough stroke thickness.
- `underline_y: f32` - Y position of the underline in the text layout.
- `underline_thickness: f32` - Underline stroke thickness.

**Methods:**

- `fn strikethrough_position(self: &Self) -> Vec2` - Returns the center of the strikethrough in the text layout.
- `fn strikethrough_size(self: &Self) -> Vec2` - Returns the size of the strikethrough.
- `fn underline_position(self: &Self) -> Vec2` - Returns the center of the underline in the text layout.
- `fn underline_size(self: &Self) -> Vec2` - Returns the size of the underline.

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Default**
  - `fn default() -> Self`



## bevy_text::pipeline::TextElement

*Enum*

The collected data `TextPipeline` needs from a single entity to add it to a text layout.

Each `TextElement` corresponds to either a root text entity, a [`TextSpan`](crate::TextSpan) or an [`InlineBox`](crate::InlineBox).

**Generic Parameters:**
- 'a

**Variants:**
- `Text{ text: &'a str, font: &'a crate::TextFont, color: bevy_color::Color, line_height: crate::LineHeight, letter_spacing: crate::LetterSpacing }` - Text contributed by a root text entity or a [`TextSpan`](crate::TextSpan).
- `Box(&'a crate::InlineBox)` - Space reserved in the layout by an [`InlineBox`](crate::InlineBox).

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_text::pipeline::TextLayoutInfo

*Struct*

Render information for a corresponding text block.

Contains scaled glyphs and their size. Generated via [`TextPipeline::update_text_layout_info`] when an entity has
[`TextLayout`] and [`ComputedTextBlock`] components.

**Fields:**
- `scale_factor: f32` - The target scale factor for this text layout
- `glyphs: Vec<crate::PositionedGlyph>` - Scaled and positioned glyphs in screenspace
- `run_geometry: Vec<RunGeometry>` - Geometry of each text run used to render text decorations like background colors, strikethrough, and underline.
- `size: bevy_math::Vec2` - The size of the text layout in physical pixels
- `cursor: Option<(bool, bevy_math::Rect)>` - Cursor visibility, size and position for editing
- `selection_rects: Vec<bevy_math::Rect>` - Selection rects
- `preedit_underline_rects: Vec<bevy_math::Rect>` - Underline rects for the active IME preedit/compose region.
- `inline_boxes: Vec<(bevy_ecs::entity::Entity, crate::InlineBoxKind, bevy_math::Rect)>` - inline boxes

**Methods:**

- `fn clear(self: & mut Self)` - Clear the layout, retaining capacity

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_text::pipeline::TextMeasureInfo

*Struct*

Size information for a corresponding [`ComputedTextBlock`] component.

Generated via [`TextPipeline::create_text_measure`].

**Fields:**
- `min: bevy_math::Vec2` - Minimum size for a text area in pixels, to be used when laying out widgets with taffy.
- `max: bevy_math::Vec2` - Maximum size for a text area in pixels, to be used when laying out widgets with taffy.
- `entity: bevy_ecs::entity::Entity` - The entity that is measured.

**Methods:**

- `fn compute_size(self: & mut Self, bounds: TextBounds, computed: & mut ComputedTextBlock, _font_system: & mut FontCx) -> Vec2` - Computes the size of the text area within the provided bounds.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_text::pipeline::TextPipeline

*Struct*

The `TextPipeline` is used to layout and render text blocks (see `Text`/`Text2d`).

**Methods:**

- `fn update_buffer<'a, impl Iterator<Item = (Entity, usize, TextElement<'a>)>>(self: & mut Self, fonts: &Assets<Font>, text_spans: impl Trait, linebreak: LineBreak, justify: Justify, bounds: TextBounds, scale_factor: f32, computed: & mut ComputedTextBlock, font_cx: & mut FontCx, layout_cx: & mut LayoutCx, logical_viewport_size: Vec2, base_rem_size: RemSize) -> Result<(), TextError>` - Shapes and lays out text spans into the computed buffer.
- `fn create_text_measure<'a, impl Iterator<Item = (Entity, usize, TextElement<'a>)>>(self: & mut Self, entity: Entity, fonts: &Assets<Font>, text_spans: impl Trait, scale_factor: f32, layout: &TextLayout, computed: & mut ComputedTextBlock, font_system: & mut FontCx, layout_cx: & mut LayoutCx, logical_viewport_size: Vec2, base_rem_size: RemSize) -> Result<TextMeasureInfo, TextError>` - Queues text for measurement.
- `fn update_text_layout_info(self: & mut Self, layout_info: & mut TextLayoutInfo, font_atlas_set: & mut FontAtlasSet, textures: & mut Assets<Image>, computed: & mut ComputedTextBlock, scale_cx: & mut ScaleCx, bounds: TextBounds, justify: Justify, hinting: FontHinting) -> Result<(), TextError>` - Update [`TextLayoutInfo`] with the new [`PositionedGlyph`] layout.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



