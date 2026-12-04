**bevy_ui_render**

# Module: bevy_ui_render

## Contents

**Modules**

- [`box_shadow`](#box_shadow) - Box shadows rendering
- [`clipping`](#clipping)
- [`prelude`](#prelude)
- [`render_pass`](#render_pass)
- [`shader_flags`](#shader_flags) - The values here should match the values for the constants in `ui.wesl`
- [`stack_z_offsets`](#stack_z_offsets) - Local Z offsets of "extracted nodes" for a given entity. These exist to allow rendering multiple "extracted nodes"
- [`ui_material`](#ui_material)
- [`ui_texture_slice_pipeline`](#ui_texture_slice_pipeline)

**Structs**

- [`BoxShadowSamples`](#boxshadowsamples) - Number of shadow samples.
- [`CachedUiViewData`](#cacheduiviewdata) - Information that [`extract_ui_camera_view`] maintains about each view that
- [`ExtractedGlyph`](#extractedglyph)
- [`ExtractedUiNode`](#extracteduinode)
- [`ExtractedUiNodes`](#extracteduinodes) - The list of UI nodes, as well as the set of nodes that changed.
- [`ImageNodeBindGroups`](#imagenodebindgroups)
- [`UiBatch`](#uibatch)
- [`UiCameraMap`](#uicameramap)
- [`UiCameraMapper`](#uicameramapper) - Helper for mapping UI target camera entities to their corresponding render entities,
- [`UiCameraView`](#uicameraview) - A render-world component that lives on the main render target view and
- [`UiMeta`](#uimeta)
- [`UiRenderPlugin`](#uirenderplugin)
- [`UiViewTarget`](#uiviewtarget) - A render-world component that lives on the UI view and specifies the

**Enums**

- [`ExtractedUiItem`](#extracteduiitem)
- [`NodeType`](#nodetype) - The type of UI node.
- [`RenderUiSystems`](#renderuisystems)
- [`UiAntiAlias`](#uiantialias) - Marker for controlling whether UI is rendered with or without anti-aliasing

**Functions**

- [`clear_batches`](#clear_batches) - A render-world system that removes all [`UiBatch`] components.
- [`extract_inline_images`](#extract_inline_images)
- [`extract_text_decorations`](#extract_text_decorations)
- [`extract_text_sections`](#extract_text_sections)
- [`extract_text_shadows`](#extract_text_shadows)
- [`extract_ui_camera_view`](#extract_ui_camera_view) - Extracts all UI elements associated with a camera into the render world.
- [`extract_uinode_background_colors`](#extract_uinode_background_colors)
- [`extract_uinode_borders`](#extract_uinode_borders)
- [`extract_uinode_changes`](#extract_uinode_changes) - A render-world system that scans for any UI nodes that have changed and
- [`extract_uinode_images`](#extract_uinode_images)
- [`extract_viewport_nodes`](#extract_viewport_nodes)
- [`prepare_uinodes`](#prepare_uinodes)
- [`queue_uinodes`](#queue_uinodes)

---

## bevy_ui_render::BoxShadowSamples

*Struct*

Number of shadow samples.
A larger value will result in higher quality shadows.
Default is 4, values higher than ~10 offer diminishing returns.

```
use bevy_camera::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ui::prelude::*;
use bevy_ui_render::prelude::*;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        BoxShadowSamples(6),
    ));
}
```

**Tuple Struct**: `(u32)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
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
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ui_render::CachedUiViewData

*Struct*

Information that [`extract_ui_camera_view`] maintains about each view that
it has seen.



## bevy_ui_render::ExtractedGlyph

*Struct*

**Fields:**
- `color: bevy_color::LinearRgba`
- `translation: bevy_math::Vec2`
- `rect: bevy_math::Rect`



## bevy_ui_render::ExtractedUiItem

*Enum*

**Variants:**
- `Node{ color: bevy_color::LinearRgba, rect: bevy_math::Rect, atlas_scaling: Option<bevy_math::Vec2>, flip_x: bool, flip_y: bool, border_radius: bevy_ui::ResolvedBorderRadius, border: bevy_sprite::BorderRect, node_type: NodeType }`
- `Glyphs{ glyphs: Vec<ExtractedGlyph> }` - A contiguous sequence of text glyphs from the same section



## bevy_ui_render::ExtractedUiNode

*Struct*

**Fields:**
- `z_order: f32`
- `image: bevy_asset::AssetId<Image>`
- `clip: Option<bevy_ui::CalculatedClip>`
- `item: ExtractedUiItem`
- `transform: bevy_math::Affine2`



## bevy_ui_render::ExtractedUiNodes

*Struct*

The list of UI nodes, as well as the set of nodes that changed.

This is a two-level data structure so that we can quickly remove all
gradients associated with a main-world entity when it changes.

**Fields:**
- `uinodes: bevy_render::sync_world::MainEntityHashMap<(Entity, bevy_ecs::entity::EntityIndexMap<ExtractedUiNode>)>` - The list of UI nodes grouped by their main-world entity, along with
- `changed: bevy_render::sync_world::MainEntityHashSet` - UI nodes that changed this frame.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::ImageNodeBindGroups

*Struct*

**Fields:**
- `values: bevy_platform::collections::HashMap<bevy_asset::AssetId<Image>, BindGroup>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::NodeType

*Enum*

The type of UI node.
This is used to determine how to render the UI node.

**Variants:**
- `Rect`
- `Inverted`
- `Border(u32)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ui_render::RenderUiSystems

*Enum*

**Variants:**
- `ExtractChanges`
- `ExtractCameraViews`
- `ExtractBoxShadows`
- `ExtractBackgrounds`
- `ExtractImages`
- `ExtractTextureSlice`
- `ExtractBorders`
- `ExtractViewportNodes`
- `ExtractTextBackgrounds`
- `ExtractTextShadows`
- `ExtractText`
- `ExtractCursor`
- `ExtractDebug`
- `ExtractGradient`
- `ExtractInlineImages`

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ui_render::UiAntiAlias

*Enum*

Marker for controlling whether UI is rendered with or without anti-aliasing
in a camera. By default, UI is always anti-aliased.

**Note:** This does not affect text anti-aliasing. For that, use the `font_smoothing` property of the [`TextFont`](bevy_text::TextFont) component.

```
use bevy_camera::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ui::prelude::*;
use bevy_ui_render::prelude::*;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        // This will cause all UI in this camera to be rendered without
        // anti-aliasing
        UiAntiAlias::Off,
    ));
}
```

**Variants:**
- `On` - UI will render with anti-aliasing
- `Off` - UI will render without anti-aliasing

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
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



## bevy_ui_render::UiBatch

*Struct*

**Fields:**
- `range: core::ops::Range<u32>`
- `image: bevy_asset::AssetId<Image>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::UiCameraMap

*Struct*

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn get_mapper(self: &'w Self) -> UiCameraMapper<'w, 's>` - Creates a [`UiCameraMapper`] for performing repeated camera-to-render-entity lookups.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_ui_render::UiCameraMapper

*Struct*

Helper for mapping UI target camera entities to their corresponding render entities,
with caching to avoid repeated lookups for the same camera.

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn map(self: & mut Self, computed_target: &ComputedUiTargetCamera) -> Option<Entity>` - Returns the render entity corresponding to the given [`ComputedUiTargetCamera`]'s camera, or none if no corresponding entity was found.
- `fn current_camera(self: &Self) -> Option<Entity>` - Returns the cached camera entity from the last successful `map` call.



## bevy_ui_render::UiCameraView

*Struct*

A render-world component that lives on the main render target view and
specifies the corresponding UI view.

For example, if UI is being rendered to a 3D camera, this component lives on
the 3D camera and contains the entity corresponding to the UI view.
Entity id of the temporary render entity with the corresponding extracted UI view.

**Tuple Struct**: `(Entity)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::UiMeta

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::UiRenderPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::UiViewTarget

*Struct*

A render-world component that lives on the UI view and specifies the
corresponding main render target view.

For example, if the UI is being rendered to a 3D camera, this component
lives on the UI view and contains the entity corresponding to the 3D camera.

This is the inverse of [`UiCameraView`].

**Tuple Struct**: `(Entity)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## Module: box_shadow

Box shadows rendering



## bevy_ui_render::clear_batches

*Function*

A render-world system that removes all [`UiBatch`] components.

They're currently rebuilt from scratch every frame, so we have to remove
them.

This is run during the render cleanup phase.

```rust
fn clear_batches(commands: Commands, batches_query: Query<Entity, With<UiBatch>>)
```



## Module: clipping



## bevy_ui_render::extract_inline_images

*Function*

```rust
fn extract_inline_images(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, uinode_query: bevy_render::Extract<Query<(Entity, &bevy_text::TextLayoutInfo, &bevy_ui::ComputedUiTargetCamera, &bevy_camera::visibility::InheritedVisibility, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedNode)>>, inline_image_query: bevy_render::Extract<Query<&bevy_ui::widget::InlineImage, With<bevy_text::InlineBox>>>, camera_map: bevy_render::Extract<UiCameraMap>)
```



## bevy_ui_render::extract_text_decorations

*Function*

```rust
fn extract_text_decorations(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, uinode_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_text::ComputedTextBlock, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_text::TextLayoutInfo, Option<&bevy_text::EditableText>)>>, text_background_colors_query: bevy_render::Extract<Query<(AnyOf<(&bevy_text::TextBackgroundColor, &bevy_text::Strikethrough, &bevy_text::Underline)>, &bevy_text::TextColor, Option<&bevy_text::StrikethroughColor>, Option<&bevy_text::UnderlineColor>)>>, camera_map: bevy_render::Extract<UiCameraMap>)
```



## bevy_ui_render::extract_text_sections

*Function*

```rust
fn extract_text_sections(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, uinode_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_text::ComputedTextBlock, &bevy_text::TextColor, &bevy_text::TextLayoutInfo, Option<&bevy_text::EditableText>, Option<&bevy_text::TextCursorStyle>)>>, text_styles: bevy_render::Extract<Query<&bevy_text::TextColor>>, camera_map: bevy_render::Extract<UiCameraMap>)
```



## bevy_ui_render::extract_text_shadows

*Function*

```rust
fn extract_text_shadows(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, uinode_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_ui::ComputedUiTargetCamera, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_text::TextLayoutInfo, &bevy_ui::widget::TextShadow, &bevy_text::ComputedTextBlock, Option<&bevy_text::EditableText>)>>, text_decoration_query: bevy_render::Extract<Query<(Has<bevy_text::Strikethrough>, Has<bevy_text::Underline>)>>, camera_map: bevy_render::Extract<UiCameraMap>)
```



## bevy_ui_render::extract_ui_camera_view

*Function*

Extracts all UI elements associated with a camera into the render world.

```rust
fn extract_ui_camera_view(commands: Commands, transparent_render_phases: ResMut<bevy_render::ViewSortedRenderPhases<TransparentUi>>, query: bevy_render::Extract<Query<(Entity, bevy_render::RenderEntity, &bevy_camera::Camera, Option<&UiAntiAlias>, Option<&BoxShadowSamples>), Or<(With<bevy_camera::Camera2d>, With<bevy_camera::Camera3d>)>>>, main_pass_formats: Res<bevy_render::camera::CameraMainPassTextureFormats>, live_entities: Local<bevy_platform::collections::HashSet<bevy_render::RetainedViewEntity>>, cached_ui_view_data: Local<bevy_render::sync_world::MainEntityHashMap<CachedUiViewData>>, removed_cameras_query: bevy_render::Extract<RemovedComponents<bevy_camera::Camera>>, cameras_updated_this_frame: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_ui_render::extract_uinode_background_colors

*Function*

```rust
fn extract_uinode_background_colors(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, uinode_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_ui::BackgroundColor, Option<&bevy_ui::OuterColor>)>>, camera_map: bevy_render::Extract<UiCameraMap>)
```



## bevy_ui_render::extract_uinode_borders

*Function*

```rust
fn extract_uinode_borders(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, uinode_query: bevy_render::Extract<Query<(Entity, Option<&bevy_ui::Node>, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, AnyOf<(&bevy_ui::BorderColor, &bevy_ui::Outline)>)>>, camera_map: bevy_render::Extract<UiCameraMap>)
```



## bevy_ui_render::extract_uinode_changes

*Function*

A render-world system that scans for any UI nodes that have changed and
removes the render world data associated with them.

```rust
fn extract_uinode_changes(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, all_uinodes_query: bevy_render::Extract<Query<Entity, (With<bevy_ui::ComputedNode>, With<bevy_ui::ComputedStackIndex>, With<bevy_ui::UiGlobalTransform>, With<bevy_camera::visibility::InheritedVisibility>, With<bevy_ui::ComputedUiTargetCamera>)>>, changed_uinodes_query: bevy_render::Extract<Query<Entity, ((With<bevy_ui::ComputedNode>, With<bevy_ui::ComputedStackIndex>, With<bevy_ui::UiGlobalTransform>, With<bevy_camera::visibility::InheritedVisibility>, With<bevy_ui::ComputedUiTargetCamera>), Or<(Or<(Changed<bevy_ui::ComputedNode>, Changed<bevy_ui::ComputedStackIndex>, Changed<bevy_ui::UiGlobalTransform>, Changed<bevy_camera::visibility::InheritedVisibility>, Changed<bevy_ui::CalculatedClip>, Changed<bevy_ui::ComputedUiTargetCamera>, Changed<bevy_ui::BackgroundColor>, Changed<bevy_ui::OuterColor>)>, Or<(Changed<bevy_ui::widget::ImageNode>, Changed<bevy_ui::widget::ImageNodeSize>, Changed<bevy_ui::BorderColor>, Changed<bevy_ui::Outline>, Changed<bevy_ui::widget::ViewportNode>, Changed<bevy_text::ComputedTextBlock>, Changed<bevy_text::TextColor>, Changed<bevy_text::TextLayoutInfo>)>, Or<(Changed<bevy_text::TextCursorStyle>, Changed<bevy_ui::widget::TextShadow>, Changed<bevy_ui::BackgroundGradient>, Changed<bevy_ui::BorderGradient>, Changed<bevy_ui::BoxShadow>, Changed<bevy_text::EditableText>, Changed<bevy_text::Underline>, Changed<bevy_text::Strikethrough>)>, Or<(Changed<bevy_text::StrikethroughColor>, Changed<bevy_text::UnderlineColor>)>)>)>>, changed_debug_options_query: bevy_render::Extract<Query<Entity, ((With<bevy_ui::ComputedNode>, With<bevy_ui::ComputedStackIndex>, With<bevy_ui::UiGlobalTransform>, With<bevy_camera::visibility::InheritedVisibility>, With<bevy_ui::ComputedUiTargetCamera>), Changed<UiDebugOptions>)>>, text_span_query: bevy_render::Extract<Query<Entity, (Or<(With<bevy_text::TextSpan>, With<bevy_ui::widget::InlineImage>)>, Or<(Changed<bevy_ui::widget::InlineImage>, Changed<bevy_text::TextColor>, Changed<bevy_text::TextBackgroundColor>, Changed<bevy_text::Underline>, Changed<bevy_text::Strikethrough>, Changed<bevy_text::StrikethroughColor>, Changed<bevy_text::UnderlineColor>)>)>>, text_span_parent_query: bevy_render::Extract<Query<&ChildOf, Or<(With<bevy_text::TextSpan>, With<bevy_text::InlineBox>)>>>, text_query: bevy_render::Extract<Query<Entity, With<bevy_ui::widget::Text>>>, (removed_computed_node_query, removed_computed_stack_index_query, removed_ui_global_transform_query, removed_inherited_visibility_query, removed_calculated_clip_query, removed_computed_ui_target_camera_query, removed_background_color_query, removed_outer_color_query): (bevy_render::Extract<RemovedComponents<bevy_ui::ComputedNode>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedStackIndex>>, bevy_render::Extract<RemovedComponents<bevy_ui::UiGlobalTransform>>, bevy_render::Extract<RemovedComponents<bevy_camera::visibility::InheritedVisibility>>, bevy_render::Extract<RemovedComponents<bevy_ui::CalculatedClip>>, bevy_render::Extract<RemovedComponents<bevy_ui::ComputedUiTargetCamera>>, bevy_render::Extract<RemovedComponents<bevy_ui::BackgroundColor>>, bevy_render::Extract<RemovedComponents<bevy_ui::OuterColor>>), (removed_image_node_query, removed_image_node_size_query, removed_border_color_query, removed_outline_query, removed_viewport_node_query, removed_computed_text_block_query, removed_text_color_query, removed_text_layout_info_query): (bevy_render::Extract<RemovedComponents<bevy_ui::widget::ImageNode>>, bevy_render::Extract<RemovedComponents<bevy_ui::widget::ImageNodeSize>>, bevy_render::Extract<RemovedComponents<bevy_ui::BorderColor>>, bevy_render::Extract<RemovedComponents<bevy_ui::Outline>>, bevy_render::Extract<RemovedComponents<bevy_ui::widget::ViewportNode>>, bevy_render::Extract<RemovedComponents<bevy_text::ComputedTextBlock>>, bevy_render::Extract<RemovedComponents<bevy_text::TextColor>>, bevy_render::Extract<RemovedComponents<bevy_text::TextLayoutInfo>>), (removed_text_cursor_style_query, removed_text_shadow_query, removed_background_gradient_query, removed_border_gradient_query, removed_box_shadow_query, removed_editable_text_query, removed_underline_query, removed_strikethrough_query): (bevy_render::Extract<RemovedComponents<bevy_text::TextCursorStyle>>, bevy_render::Extract<RemovedComponents<bevy_ui::widget::TextShadow>>, bevy_render::Extract<RemovedComponents<bevy_ui::BackgroundGradient>>, bevy_render::Extract<RemovedComponents<bevy_ui::BorderGradient>>, bevy_render::Extract<RemovedComponents<bevy_ui::BoxShadow>>, bevy_render::Extract<RemovedComponents<bevy_text::EditableText>>, bevy_render::Extract<RemovedComponents<bevy_text::Underline>>, bevy_render::Extract<RemovedComponents<bevy_text::Strikethrough>>), (removed_strikethrough_color_query, removed_underline_color_query, removed_inline_image_query): (bevy_render::Extract<RemovedComponents<bevy_text::StrikethroughColor>>, bevy_render::Extract<RemovedComponents<bevy_text::UnderlineColor>>, bevy_render::Extract<RemovedComponents<bevy_ui::widget::InlineImage>>), removed_debug_options_query: bevy_render::Extract<RemovedComponents<UiDebugOptions>>, global_ui_debug_options: bevy_render::Extract<Res<GlobalUiDebugOptions>>, extra_nodes_to_invalidate: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_ui_render::extract_uinode_images

*Function*

```rust
fn extract_uinode_images(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, texture_atlases: bevy_render::Extract<Res<bevy_asset::Assets<TextureAtlasLayout>>>, uinode_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_ui::widget::ImageNode, &bevy_ui::widget::ImageNodeSize)>>, camera_map: bevy_render::Extract<UiCameraMap>)
```



## bevy_ui_render::extract_viewport_nodes

*Function*

```rust
fn extract_viewport_nodes(commands: Commands, extracted_uinodes: ResMut<ExtractedUiNodes>, camera_query: bevy_render::Extract<Query<(&bevy_camera::Camera, &bevy_camera::RenderTarget)>>, uinode_query: bevy_render::Extract<Query<(Entity, &bevy_ui::ComputedNode, &bevy_ui::ComputedStackIndex, &bevy_ui::UiGlobalTransform, &bevy_camera::visibility::InheritedVisibility, Option<&bevy_ui::CalculatedClip>, &bevy_ui::ComputedUiTargetCamera, &bevy_ui::widget::ViewportNode)>>, camera_map: bevy_render::Extract<UiCameraMap>)
```



## Module: prelude



## bevy_ui_render::prepare_uinodes

*Function*

```rust
fn prepare_uinodes(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, pipeline_cache: Res<PipelineCache>, ui_meta: ResMut<UiMeta>, extracted_uinodes: Res<ExtractedUiNodes>, view_uniforms: Res<bevy_render::ViewUniforms>, ui_pipeline: Res<UiPipeline>, image_bind_groups: ResMut<ImageNodeBindGroups>, gpu_images: Res<bevy_render::render_asset::RenderAssets<bevy_render::texture::GpuImage>>, phases: ResMut<bevy_render::ViewSortedRenderPhases<TransparentUi>>, events: Res<bevy_sprite_render::SpriteAssetEvents>, previous_len: Local<usize>)
```



## bevy_ui_render::queue_uinodes

*Function*

```rust
fn queue_uinodes(extracted_uinodes: Res<ExtractedUiNodes>, ui_pipeline: Res<UiPipeline>, pipelines: ResMut<SpecializedRenderPipelines<UiPipeline>>, transparent_render_phases: ResMut<bevy_render::ViewSortedRenderPhases<TransparentUi>>, render_views: Query<(&UiCameraView, Option<&UiAntiAlias>), With<bevy_render::ExtractedView>>, camera_views: Query<&bevy_render::ExtractedView>, pipeline_cache: Res<PipelineCache>, draw_functions: Res<bevy_render::DrawFunctions<TransparentUi>>)
```



## Module: render_pass



## Module: shader_flags

The values here should match the values for the constants in `ui.wesl`



## Module: stack_z_offsets

Local Z offsets of "extracted nodes" for a given entity. These exist to allow rendering multiple "extracted nodes"
for a given source entity (ex: render both a background color _and_ a custom material for a given node).

When possible these offsets should be defined in _this_ module to ensure z-index coordination across contexts.
When this is _not_ possible, pick a suitably unique index unlikely to clash with other things (ex: `0.1826823` not `0.1`).

Offsets should be unique for a given node entity to avoid z fighting.
These should pretty much _always_ be larger than -0.5 and smaller than 0.5 to avoid clipping into nodes
above / below the current node in the stack.

A z-index of 0.0 is the baseline, which is used as the primary "background color" of the node.

Note that nodes "stack" on each other, so a negative offset on the node above could clip _into_
a positive offset on a node below.



## Module: ui_material



## Module: ui_texture_slice_pipeline



