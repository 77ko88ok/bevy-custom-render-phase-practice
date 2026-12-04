**bevy_ui > focus**

# Module: focus

## Contents

**Structs**

- [`NodeQuery`](#nodequery) - Main query for [`ui_focus_system`]
- [`NodeQueryItem`](#nodequeryitem) - Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NodeQuery`], returned when iterating over query results.
- [`NodeQueryReadOnly`](#nodequeryreadonly) - Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) type for a read-only variant of [`NodeQuery`].
- [`NodeQueryReadOnlyItem`](#nodequeryreadonlyitem) - Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NodeQueryReadOnly`], returned when iterating over query results.
- [`RelativeCursorPosition`](#relativecursorposition) - A component storing the position of the mouse relative to the node, (0., 0.) being the center and (0.5, 0.5) being the bottom-right
- [`State`](#state) - Contains entities whose Interaction should be set to None

**Enums**

- [`DeprecatedInteraction`](#deprecatedinteraction) - Describes what type of input interaction has occurred for a UI node.
- [`FocusPolicy`](#focuspolicy) - Describes whether the node should block interactions with lower nodes

**Functions**

- [`ui_focus_system`](#ui_focus_system) - The system that sets Interaction for all UI elements based on the mouse cursor activity

**Type Aliases**

- [`Interaction`](#interaction)

---

## bevy_ui::focus::DeprecatedInteraction

*Enum*

Describes what type of input interaction has occurred for a UI node.

This is commonly queried with a `Changed<Interaction>` filter.

Updated in [`ui_focus_system`].

If a UI node has both [`Interaction`] and [`InheritedVisibility`] components,
[`Interaction`] will always be [`Interaction::None`]
when [`InheritedVisibility::get()`] is false.
This ensures that hidden UI nodes are not interactable,
and do not end up stuck in an active state if hidden at the wrong time.

Note that you can also control the visibility of a node using the [`Display`](crate::ui_node::Display) property,
which fully collapses it during layout calculations.

# See also

- [`Button`](crate::widget::Button) which requires this component
- [`RelativeCursorPosition`] to obtain the position of the cursor relative to current node

**Variants:**
- `Pressed` - The node has been pressed.
- `Hovered` - The node has been hovered over
- `None` - Nothing has happened

**Traits:** Copy, Eq

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ui::focus::FocusPolicy

*Enum*

Describes whether the node should block interactions with lower nodes

**Variants:**
- `Block` - Blocks interaction
- `Pass` - Lets interaction pass through

**Traits:** Copy, Eq

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`



## bevy_ui::focus::Interaction

*Type Alias*: `DeprecatedInteraction`



## bevy_ui::focus::NodeQuery

*Struct*

Main query for [`ui_focus_system`]

**Traits:** IterQueryData, SingleEntityQueryData, ArchetypeQueryData

**Trait Implementations:**

- **QueryData**
  - `fn shrink<'__wlong, '__wshort, '__s>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn provide_extra_access(state: & mut <Self as >::State, access: & mut bevy_ecs::query::Access, available_access: &bevy_ecs::query::Access)`
  - `fn fetch<'__w, '__s>(_state: &'__s <Self as >::State, _fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _entity: bevy_ecs::entity::Entity, _table_row: bevy_ecs::storage::TableRow) -> ::core::option::Option<<Self as >::Item>` - SAFETY: we call `fetch` for each member that implements `Fetch`.
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`
- **WorldQuery**
  - `fn shrink_fetch<'__wlong, '__wshort>(fetch: <NodeQuery as bevy_ecs::query::WorldQuery>::Fetch) -> <NodeQuery as bevy_ecs::query::WorldQuery>::Fetch`
  - `fn init_fetch<'__w, '__s>(_world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'__w>, state: &'__s <Self as >::State, _last_run: bevy_ecs::change_detection::Tick, _this_run: bevy_ecs::change_detection::Tick) -> <Self as bevy_ecs::query::WorldQuery>::Fetch`
  - `fn set_archetype<'__w, '__s>(_fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _state: &'__s <Self as >::State, _archetype: &'__w bevy_ecs::archetype::Archetype, _table: &'__w bevy_ecs::storage::Table)` - SAFETY: we call `set_archetype` for each member that implements `Fetch`
  - `fn set_table<'__w, '__s>(_fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _state: &'__s <Self as >::State, _table: &'__w bevy_ecs::storage::Table)` - SAFETY: we call `set_table` for each member that implements `Fetch`
  - `fn update_component_access(state: &<Self as >::State, _access: & mut bevy_ecs::query::FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: ::core::option::Option<&str>, _component_access_set: & mut bevy_ecs::query::FilteredAccessSet, _world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell)`
  - `fn init_state(world: & mut bevy_ecs::world::World) -> NodeQueryState`
  - `fn get_state(components: &bevy_ecs::component::Components) -> ::core::option::Option<NodeQueryState>`
  - `fn matches_component_set<impl ::core::ops::Fn(bevy_ecs::component::ComponentId) -> bool>(state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'__w>(_item: <Self as >::Item) -> <Self as >::Item`



## bevy_ui::focus::NodeQueryItem

*Struct*

Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NodeQuery`], returned when iterating over query results.

**Generic Parameters:**
- '__w
- '__s



## bevy_ui::focus::NodeQueryReadOnly

*Struct*

Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) type for a read-only variant of [`NodeQuery`].

**Traits:** ReadOnlyQueryData, IterQueryData, SingleEntityQueryData, ArchetypeQueryData

**Trait Implementations:**

- **ReleaseStateQueryData**
  - `fn release_state<'__w>(_item: <Self as >::Item) -> <Self as >::Item`
- **WorldQuery**
  - `fn shrink_fetch<'__wlong, '__wshort>(fetch: <NodeQueryReadOnly as bevy_ecs::query::WorldQuery>::Fetch) -> <NodeQueryReadOnly as bevy_ecs::query::WorldQuery>::Fetch`
  - `fn init_fetch<'__w, '__s>(_world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'__w>, state: &'__s <Self as >::State, _last_run: bevy_ecs::change_detection::Tick, _this_run: bevy_ecs::change_detection::Tick) -> <Self as bevy_ecs::query::WorldQuery>::Fetch`
  - `fn set_archetype<'__w, '__s>(_fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _state: &'__s <Self as >::State, _archetype: &'__w bevy_ecs::archetype::Archetype, _table: &'__w bevy_ecs::storage::Table)` - SAFETY: we call `set_archetype` for each member that implements `Fetch`
  - `fn set_table<'__w, '__s>(_fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _state: &'__s <Self as >::State, _table: &'__w bevy_ecs::storage::Table)` - SAFETY: we call `set_table` for each member that implements `Fetch`
  - `fn update_component_access(state: &<Self as >::State, _access: & mut bevy_ecs::query::FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: ::core::option::Option<&str>, _component_access_set: & mut bevy_ecs::query::FilteredAccessSet, _world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell)`
  - `fn init_state(world: & mut bevy_ecs::world::World) -> NodeQueryState`
  - `fn get_state(components: &bevy_ecs::component::Components) -> ::core::option::Option<NodeQueryState>`
  - `fn matches_component_set<impl ::core::ops::Fn(bevy_ecs::component::ComponentId) -> bool>(state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell)`
- **QueryData**
  - `fn shrink<'__wlong, '__wshort, '__s>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn provide_extra_access(state: & mut <Self as >::State, access: & mut bevy_ecs::query::Access, available_access: &bevy_ecs::query::Access)`
  - `fn fetch<'__w, '__s>(_state: &'__s <Self as >::State, _fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _entity: bevy_ecs::entity::Entity, _table_row: bevy_ecs::storage::TableRow) -> ::core::option::Option<<Self as >::Item>` - SAFETY: we call `fetch` for each member that implements `Fetch`.
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`



## bevy_ui::focus::NodeQueryReadOnlyItem

*Struct*

Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NodeQueryReadOnly`], returned when iterating over query results.

**Generic Parameters:**
- '__w
- '__s



## bevy_ui::focus::RelativeCursorPosition

*Struct*

A component storing the position of the mouse relative to the node, (0., 0.) being the center and (0.5, 0.5) being the bottom-right
If the mouse is not over the node, the value will go beyond the range of (-0.5, -0.5) to (0.5, 0.5)

It can be used alongside [`Interaction`] to get the position of the press.

The component is updated when it is in the same entity with [`ComputedNode`].

**Fields:**
- `cursor_over: bool` - True if the cursor position is over an unclipped area of the Node.
- `normalized: Option<bevy_math::Vec2>` - Cursor position relative to the size and position of the Node.

**Methods:**

- `fn cursor_over(self: &Self) -> bool` - A helper function to check if the mouse is over the node

**Traits:** Copy

**Trait Implementations:**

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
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
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ui::focus::State

*Struct*

Contains entities whose Interaction should be set to None

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ui::focus::ui_focus_system

*Function*

The system that sets Interaction for all UI elements based on the mouse cursor activity

Entities with a hidden [`InheritedVisibility`] are always treated as released.

```rust
fn ui_focus_system(hovered_nodes: bevy_ecs::Local<Vec<bevy_ecs::Entity>>, state: bevy_ecs::Local<State>, camera_query: bevy_ecs::Query<(bevy_ecs::Entity, &bevy_camera::Camera, &bevy_camera::RenderTarget)>, primary_window: bevy_ecs::Query<bevy_ecs::Entity, bevy_ecs::With<bevy_window::PrimaryWindow>>, windows: bevy_ecs::Query<&bevy_window::Window>, mouse_button_input: bevy_ecs::Res<bevy_input::ButtonInput<bevy_input::mouse::MouseButton>>, touches_input: bevy_ecs::Res<bevy_input::touch::Touches>, ui_stack: bevy_ecs::Res<crate::UiStack>, node_query: bevy_ecs::Query<NodeQuery>)
```



