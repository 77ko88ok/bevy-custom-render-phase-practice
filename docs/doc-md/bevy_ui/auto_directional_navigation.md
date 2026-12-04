**bevy_ui > auto_directional_navigation**

# Module: auto_directional_navigation

## Contents

**Structs**

- [`AutoDirectionalNavigation`](#autodirectionalnavigation) - Marker component to enable automatic directional navigation to and from the entity.
- [`AutoDirectionalNavigator`](#autodirectionalnavigator) - A system parameter for combining manual and auto navigation between focusable entities in a directional way.

---

## bevy_ui::auto_directional_navigation::AutoDirectionalNavigation

*Struct*

Marker component to enable automatic directional navigation to and from the entity.

Simply add this component to your UI entities so that the navigation algorithm will
consider this entity in its calculations:

```rust
# use bevy_ecs::prelude::*;
# use bevy_ui::auto_directional_navigation::AutoDirectionalNavigation;
fn spawn_auto_nav_button(mut commands: Commands) {
    commands.spawn((
        // ... Button, Node, etc. ...
        AutoDirectionalNavigation::default(), // That's it!
    ));
}
```

# Multi-Layer UIs and Z-Index

**Important**: Automatic navigation is currently **z-index agnostic** and treats
all entities with `AutoDirectionalNavigation` as a flat set, regardless of which UI layer
or z-index they belong to. This means navigation may jump between different layers (e.g.,
from a background menu to an overlay popup).

**Workarounds** for multi-layer UIs:

1. **Per-layer manual edge generation**: Query entities by layer and call
   [`auto_generate_navigation_edges()`](bevy_input_focus::directional_navigation::auto_generate_navigation_edges)
   separately for each layer:
   ```rust,ignore
   for layer in &layers {
       let nodes: Vec<FocusableArea> = query_layer(layer).collect();
       auto_generate_navigation_edges(&mut nav_map, &nodes, &config);
   }
   ```

2. **Manual cross-layer navigation**: Use
   [`DirectionalNavigationMap::add_edge()`](bevy_input_focus::directional_navigation::DirectionalNavigationMap::add_edge)
   to define explicit connections between layers (e.g., "Back" button to main menu).

3. **Remove component when layer is hidden**: Dynamically add/remove
   [`AutoDirectionalNavigation`] based on which layers are currently active.

See issue [#21679](https://github.com/bevyengine/bevy/issues/21679) for planned
improvements to layer-aware automatic navigation.

# Opting Out

To disable automatic navigation for specific entities:

- **Remove the component**: Simply don't add [`AutoDirectionalNavigation`] to entities
  that should only use manual navigation edges.
- **Dynamically toggle**: Remove/insert the component at runtime to enable/disable
  automatic navigation as needed.

Manual edges defined via [`DirectionalNavigationMap`](bevy_input_focus::directional_navigation::DirectionalNavigationMap)
will override any automatically calculated edges.

# Additional Requirements

Entities must also have:
- [`ComputedNode`] - for size information
- [`UiGlobalTransform`] - for position information

These are automatically added by `bevy_ui` when you spawn UI entities.

# Custom UI Systems

For custom UI frameworks, you can call
[`auto_generate_navigation_edges`](bevy_input_focus::directional_navigation::auto_generate_navigation_edges)
directly in your own system instead of using this component.

**Fields:**
- `respect_tab_order: bool` - Whether to also consider `TabIndex` for navigation order hints.

**Traits:** Copy

**Trait Implementations:**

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
- **Default**
  - `fn default() -> Self`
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
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ui::auto_directional_navigation::AutoDirectionalNavigator

*Struct*

A system parameter for combining manual and auto navigation between focusable entities in a directional way.
This wraps the [`DirectionalNavigation`] system parameter provided by `bevy_input_focus` and
augments it with auto directional navigation.
To use, the [`DirectionalNavigationPlugin`](bevy_input_focus::directional_navigation::DirectionalNavigationPlugin)
must be added to the app.

**Generic Parameters:**
- 'w
- 's

**Fields:**
- `manual_directional_navigation: bevy_input_focus::DirectionalNavigation<'w>` - A system parameter for the manual directional navigation system provided by `bevy_input_focus`
- `config: Res<'w, bevy_input_focus::AutoNavigationConfig>` - Configuration for the automated portion of the navigation algorithm.

**Methods:**

- `fn input_focus(self: & mut Self) -> Option<Entity>` - Returns the current input focus
- `fn navigate(self: & mut Self, direction: CompassOctant) -> Result<Entity, DirectionalNavigationError>` - Tries to find the neighbor in a given direction from the given entity. Assumes the entity is valid.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



