**bevy_ui > picking_backend**

# Module: picking_backend

## Contents

**Structs**

- [`NodeQuery`](#nodequery) - Main query from bevy's `ui_focus_system`
- [`NodeQueryItem`](#nodequeryitem) - Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NodeQuery`], returned when iterating over query results.
- [`NodeQueryReadOnly`](#nodequeryreadonly) - Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) type for a read-only variant of [`NodeQuery`].
- [`NodeQueryReadOnlyItem`](#nodequeryreadonlyitem) - Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NodeQueryReadOnly`], returned when iterating over query results.
- [`UiPickingCamera`](#uipickingcamera) - An optional component that marks cameras that should be used in the [`UiPickingPlugin`].
- [`UiPickingPlugin`](#uipickingplugin) - A plugin that adds picking support for UI nodes.
- [`UiPickingSettings`](#uipickingsettings) - Runtime settings for the [`UiPickingPlugin`].

**Functions**

- [`ui_picking`](#ui_picking) - Computes the UI node entities under each pointer.

---

## bevy_ui::picking_backend::NodeQuery

*Struct*

Main query from bevy's `ui_focus_system`

**Traits:** ArchetypeQueryData, IterQueryData, SingleEntityQueryData

**Trait Implementations:**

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
- **QueryData**
  - `fn shrink<'__wlong, '__wshort, '__s>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn provide_extra_access(state: & mut <Self as >::State, access: & mut bevy_ecs::query::Access, available_access: &bevy_ecs::query::Access)`
  - `fn fetch<'__w, '__s>(_state: &'__s <Self as >::State, _fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _entity: bevy_ecs::entity::Entity, _table_row: bevy_ecs::storage::TableRow) -> ::core::option::Option<<Self as >::Item>` - SAFETY: we call `fetch` for each member that implements `Fetch`.
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`
- **ReleaseStateQueryData**
  - `fn release_state<'__w>(_item: <Self as >::Item) -> <Self as >::Item`



## bevy_ui::picking_backend::NodeQueryItem

*Struct*

Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NodeQuery`], returned when iterating over query results.

**Generic Parameters:**
- '__w
- '__s



## bevy_ui::picking_backend::NodeQueryReadOnly

*Struct*

Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) type for a read-only variant of [`NodeQuery`].

**Traits:** ReadOnlyQueryData, IterQueryData, SingleEntityQueryData, ArchetypeQueryData

**Trait Implementations:**

- **QueryData**
  - `fn shrink<'__wlong, '__wshort, '__s>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn provide_extra_access(state: & mut <Self as >::State, access: & mut bevy_ecs::query::Access, available_access: &bevy_ecs::query::Access)`
  - `fn fetch<'__w, '__s>(_state: &'__s <Self as >::State, _fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _entity: bevy_ecs::entity::Entity, _table_row: bevy_ecs::storage::TableRow) -> ::core::option::Option<<Self as >::Item>` - SAFETY: we call `fetch` for each member that implements `Fetch`.
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`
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



## bevy_ui::picking_backend::NodeQueryReadOnlyItem

*Struct*

Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NodeQueryReadOnly`], returned when iterating over query results.

**Generic Parameters:**
- '__w
- '__s



## bevy_ui::picking_backend::UiPickingCamera

*Struct*

An optional component that marks cameras that should be used in the [`UiPickingPlugin`].

Only needed if [`UiPickingSettings::require_markers`] is set to `true`, and ignored
otherwise.

**Unit Struct**

**Trait Implementations:**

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
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_ui::picking_backend::UiPickingPlugin

*Struct*

A plugin that adds picking support for UI nodes.

This is included by default in [`UiPlugin`](crate::UiPlugin).

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_ui::picking_backend::UiPickingSettings

*Struct*

Runtime settings for the [`UiPickingPlugin`].

**Fields:**
- `require_markers: bool` - When set to `true` UI picking will only consider cameras marked with

**Traits:** Resource

**Trait Implementations:**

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
- **Default**
  - `fn default() -> Self`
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
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`



## bevy_ui::picking_backend::ui_picking

*Function*

Computes the UI node entities under each pointer.

Bevy's [`UiStack`] orders all nodes in the order they will be rendered, which is the same order
we need for determining picking.

```rust
fn ui_picking(pointers: Query<(&PointerId, &PointerLocation)>, camera_query: Query<(Entity, &bevy_camera::Camera, &bevy_camera::RenderTarget, Has<UiPickingCamera>)>, primary_window: Query<Entity, With<bevy_window::PrimaryWindow>>, settings: Res<UiPickingSettings>, ui_stack: Res<crate::UiStack>, node_query: Query<NodeQuery>, output: MessageWriter<PointerHits>, pickable_query: Query<&Pickable>)
```



