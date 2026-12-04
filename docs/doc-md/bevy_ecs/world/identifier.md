**bevy_ecs > world > identifier**

# Module: world::identifier

## Contents

**Structs**

- [`WorldId`](#worldid) - A unique identifier for a [`World`].

---

## bevy_ecs::world::identifier::WorldId

*Struct*

A unique identifier for a [`World`].

The trait [`FromWorld`] is implemented for this type, which returns the
ID of the world passed to [`FromWorld::from_world`].

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Option<Self>` - Create a new, unique [`WorldId`]. Returns [`None`] if the supply of unique

**Traits:** Copy, Eq

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(_: & mut World) -> <Self as >::State`
  - `fn init_access(_state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, _world: & mut World)`
  - `fn get_param<'world, 'state>(_: &'state  mut <Self as >::State, _: &SystemMeta, world: UnsafeWorldCell<'world>, _: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SparseSetIndex**
  - `fn sparse_set_index(self: &Self) -> usize`
  - `fn get_sparse_set_index(value: usize) -> Self`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



