**bevy_sprite > text2d**

# Module: text2d

## Contents

**Structs**

- [`Text2d`](#text2d) - The top-level 2D text component.
- [`Text2dShadow`](#text2dshadow) - Adds a shadow behind `Text2d` text

**Functions**

- [`calculate_bounds_text2d`](#calculate_bounds_text2d) - System calculating and inserting an [`Aabb`] component to entities with some
- [`update_text2d_layout`](#update_text2d_layout) - Updates the layout and size information whenever the text or style is changed.

**Type Aliases**

- [`Text2dReader`](#text2dreader) - 2d alias for [`TextReader`].
- [`Text2dWriter`](#text2dwriter) - 2d alias for [`TextWriter`].

---

## bevy_sprite::text2d::Text2d

*Struct*

The top-level 2D text component.

Adding `Text2d` to an entity will pull in required components for setting up 2d text.
[Example usage.](https://github.com/bevyengine/bevy/blob/latest/examples/2d/text2d.rs)

The string in this component is the first 'text span' in a hierarchy of text spans that are collected into
a [`ComputedTextBlock`]. See `TextSpan` for the component used by children of entities with [`Text2d`].

With `Text2d` the `justify` field of [`TextLayout`] only affects the internal alignment of a block of text and not its
relative position, which is controlled by the [`Anchor`] component.
This means that for a block of text consisting of only one line that doesn't wrap, the `justify` field will have no effect.


```
# use bevy_asset::Handle;
# use bevy_color::Color;
# use bevy_color::palettes::basic::BLUE;
# use bevy_ecs::world::World;
# use bevy_text::{Font, FontSize, Justify, TextLayout, TextFont, TextColor, TextSpan};
# use bevy_sprite::Text2d;
#
# let font_handle: Handle<Font> = Default::default();
# let mut world = World::default();
#
// Basic usage.
world.spawn(Text2d::new("hello world!"));

// With non-default style.
world.spawn((
    Text2d::new("hello world!"),
    TextFont {
        font: font_handle.clone().into(),
        font_size: FontSize::Px(60.0),
        ..Default::default()
    },
    TextColor(BLUE.into()),
));

// With text justification.
world.spawn((
    Text2d::new("hello world\nand bevy!"),
    TextLayout::justify(Justify::Center)
));

// With spans
world.spawn(Text2d::new("hello ")).with_children(|parent| {
    parent.spawn(TextSpan::new("world"));
    parent.spawn((TextSpan::new("!"), TextColor(BLUE.into())));
});
```

Viewport-based `FontSize` variants for `Text2d` are resolved based on the primary window’s logical size.

**Tuple Struct**: `(String)`

**Methods:**

- `fn new<impl Into<String>>(text: impl Trait) -> Self` - Makes a new 2d text component.

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: String) -> Self`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TextSection**
  - `fn get_text(self: &Self) -> &str`
  - `fn get_text_mut(self: & mut Self) -> & mut String`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn on_add() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **From**
  - `fn from(value: &str) -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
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



## bevy_sprite::text2d::Text2dReader

*Type Alias*: `bevy_text::TextReader<'w, 's, Text2d>`

2d alias for [`TextReader`].



## bevy_sprite::text2d::Text2dShadow

*Struct*

Adds a shadow behind `Text2d` text

Use `TextShadow` for text drawn with `bevy_ui`

**Fields:**
- `offset: bevy_math::Vec2` - Shadow displacement
- `color: bevy_color::Color` - Color of the shadow

**Traits:** Copy

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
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
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_sprite::text2d::Text2dWriter

*Type Alias*: `bevy_text::TextWriter<'w, 's, Text2d>`

2d alias for [`TextWriter`].



## bevy_sprite::text2d::calculate_bounds_text2d

*Function*

System calculating and inserting an [`Aabb`] component to entities with some
[`TextLayoutInfo`] and [`Anchor`] components, and without a [`NoFrustumCulling`] component.

Used in system set [`VisibilitySystems::CalculateBounds`](bevy_camera::visibility::VisibilitySystems::CalculateBounds).

```rust
fn calculate_bounds_text2d(commands: bevy_ecs::Commands, text_to_update_aabb: bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_text::TextLayoutInfo, &crate::Anchor, &bevy_text::TextBounds, Option<& mut bevy_camera::primitives::Aabb>), (bevy_ecs::Changed<bevy_text::TextLayoutInfo>, bevy_ecs::Without<bevy_camera::visibility::NoFrustumCulling>)>)
```



## bevy_sprite::text2d::update_text2d_layout

*Function*

Updates the layout and size information whenever the text or style is changed.
This information is computed by the [`TextPipeline`] on insertion, then stored.

## World Resources

[`ResMut<Assets<Image>>`](Assets<Image>) -- This system only adds new [`Image`] assets.
It does not modify or observe existing ones.

```rust
fn update_text2d_layout(last_logical_viewport_size: bevy_ecs::Local<bevy_math::Vec2>, target_scale_factors: bevy_ecs::Local<Vec<(f32, bevy_camera::visibility::RenderLayers)>>, reprocess_queue: bevy_ecs::Local<bevy_ecs::entity::EntityHashSet>, textures: bevy_ecs::ResMut<bevy_asset::Assets<Image>>, fonts: bevy_ecs::Res<bevy_asset::Assets<bevy_text::Font>>, camera_query: bevy_ecs::Query<(&bevy_camera::Camera, &bevy_camera::visibility::VisibleEntities, Option<&bevy_camera::visibility::RenderLayers>)>, font_atlas_set: bevy_ecs::ResMut<bevy_text::FontAtlasSet>, text_pipeline: bevy_ecs::ResMut<bevy_text::TextPipeline>, text_query: bevy_ecs::Query<(bevy_ecs::entity::Entity, bevy_ecs::Ref<Text2d>, Option<&bevy_camera::visibility::RenderLayers>, bevy_ecs::Ref<bevy_text::TextLayout>, bevy_ecs::Ref<bevy_text::TextBounds>, & mut bevy_text::TextLayoutInfo, & mut bevy_text::ComputedTextBlock, bevy_ecs::Ref<bevy_text::FontHinting>)>, text_reader: Text2dReader, font_system: bevy_ecs::ResMut<bevy_text::FontCx>, layout_cx: bevy_ecs::ResMut<bevy_text::LayoutCx>, scale_cx: bevy_ecs::ResMut<bevy_text::ScaleCx>, rem_size: bevy_ecs::Res<bevy_text::RemSize>, primary_window: Option<bevy_ecs::system::Single<&bevy_window::Window, bevy_ecs::query::With<bevy_window::PrimaryWindow>>>)
```



