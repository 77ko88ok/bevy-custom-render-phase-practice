**bevy_ui > experimental > ghost_hierarchy**

# Module: experimental::ghost_hierarchy

## Contents

**Structs**

- [`UiChildren`](#uichildren) - System param that gives access to UI children utilities.

**Type Aliases**

- [`UiRootNodes`](#uirootnodes)

---

## bevy_ui::experimental::ghost_hierarchy::UiChildren

*Struct*

System param that gives access to UI children utilities.

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn iter_ui_children(self: &'s Self, entity: Entity) -> impl Trait` - Iterates the children of `entity`.
- `fn get_parent(self: &'s Self, entity: Entity) -> Option<Entity>` - Returns the UI parent of the provided entity.
- `fn is_changed(self: &'s Self, entity: Entity) -> bool` - Given an entity in the UI hierarchy, check if its set of children has changed, e.g if children has been added/removed or if the order has changed.
- `fn is_ui_node(self: &'s Self, entity: Entity) -> bool` - Returns `true` if the given entity is either a [`Node`] or a [`GhostNode`].

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_ui::experimental::ghost_hierarchy::UiRootNodes

*Type Alias*: `Query<'w, 's, Entity, (With<crate::Node>, Without<ChildOf>)>`



