**bevy_ui**

# Module: bevy_ui

## Contents

**Modules**

- [`auto_directional_navigation`](#auto_directional_navigation) - An automatic directional navigation system, powered by the [`AutoDirectionalNavigation`]
- [`experimental`](#experimental) - Experimental features are not yet stable and may change or be removed in the future.
- [`gradients`](#gradients)
- [`interaction_states`](#interaction_states)
- [`measurement`](#measurement)
- [`picking_backend`](#picking_backend) - A picking backend for UI nodes.
- [`prelude`](#prelude) - The UI prelude.
- [`ui_transform`](#ui_transform)
- [`update`](#update) - This module contains systems that update the UI when something changes
- [`widget`](#widget) - This module contains the basic building blocks of Bevy's UI

**Structs**

- [`UiPlugin`](#uiplugin) - The basic plugin for Bevy UI
- [`UiScale`](#uiscale) - The current scale of the UI.

**Enums**

- [`UiSystems`](#uisystems) - The label enum labeling the types of systems in the Bevy UI

---

## bevy_ui::UiPlugin

*Struct*

The basic plugin for Bevy UI

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_ui::UiScale

*Struct*

The current scale of the UI.

A multiplier to fixed-sized UI values.
**Note:** This will only affect fixed UI values like [`Val::Px`]

**Tuple Struct**: `(f32)`

**Traits:** Resource

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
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
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_ui::UiSystems

*Enum*

The label enum labeling the types of systems in the Bevy UI

**Variants:**
- `Focus` - After this label, input interactions with UI entities have been updated for this frame.
- `Prepare` - All UI systems in [`PostUpdate`] will run in or after this label.
- `Propagate` - Propagate UI component values needed by layout.
- `Content` - Update content requirements before layout.
- `Layout` - After this label, the UI layout state has been updated.
- `PostLayout` - UI systems ordered after [`UiSystems::Layout`].
- `Stack` - After this label, the [`UiStack`] resource has been updated.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: auto_directional_navigation

An automatic directional navigation system, powered by the [`AutoDirectionalNavigation`]
component.

Unlike the navigation system provided by `bevy_input_focus`, the automatic directional
navigation system does not require specifying navigation edges. Just simply add the
[`AutoDirectionalNavigation`] component to your entities, and the system will automatically
calculate the navigation edges between entities based on screen position.

[`AutoDirectionalNavigator`] replaces the manual directional navigation system
provided by the [`DirectionalNavigation`] system parameter from `bevy_input_focus`. The
[`AutoDirectionalNavigator`] will first navigate using manual override edges defined in the
[`DirectionalNavigationMap`](bevy_input_focus::directional_navigation::DirectionalNavigationMap).
If no manual overrides are defined, automatic navigation will occur between entities based on
screen position.

If any resulting navigation behavior is undesired, [`AutoNavigationConfig`] can be tweaked or
manual overrides can be specified using the
[`DirectionalNavigationMap`](bevy_input_focus::directional_navigation::DirectionalNavigationMap).



## Module: experimental

Experimental features are not yet stable and may change or be removed in the future.

These features are not recommended for production use, but are available to ease experimentation
within Bevy's ecosystem. Please let us know how you are using these features and what you would
like to see improved!

These may be feature-flagged: check the `Cargo.toml` for `bevy_ui` to see what options
are available.

# Warning

Be careful when using these features, especially in concert with third-party crates,
as they may not be fully supported, functional or stable.



## Module: gradients



## Module: interaction_states



## Module: measurement



## Module: picking_backend

A picking backend for UI nodes.

# Usage

This backend does not require markers on cameras or entities to function. It will look for any
pointers using the same render target as the UI camera, and run hit tests on the UI node tree.

## Important Note

This backend completely ignores [`FocusPolicy`](crate::FocusPolicy). The design of `bevy_ui`'s
focus systems and the picking plugin are not compatible. Instead, use the optional [`Pickable`] component
to override how an entity responds to picking focus. Nodes without the [`Pickable`] component
will still trigger events and block items below it from being hovered.

## Implementation Notes

- `bevy_ui` can render on any camera with a flag, it is special, and is not tied to a particular
  camera.
- To correctly sort picks, the order of `bevy_ui` is set to be the camera order plus 0.5.
- The `position` reported in `HitData` is normalized relative to the node, with
  `(-0.5, -0.5, 0.)` at the top left and `(0.5, 0.5, 0.)` in the bottom right. Coordinates are
  relative to the entire node, not just the visible region. This backend does not provide a `normal`.



## Module: prelude

The UI prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: ui_transform



## Module: update

This module contains systems that update the UI when something changes



## Module: widget

This module contains the basic building blocks of Bevy's UI



