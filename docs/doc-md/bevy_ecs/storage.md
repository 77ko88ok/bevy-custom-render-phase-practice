**bevy_ecs > storage**

# Module: storage

## Contents

**Structs**

- [`Storages`](#storages) - The raw data stores of a [`World`](crate::world::World)

---

## bevy_ecs::storage::Storages

*Struct*

The raw data stores of a [`World`](crate::world::World)

**Fields:**
- `sparse_sets: SparseSets` - Backing storage for [`SparseSet`] components.
- `tables: Tables` - Backing storage for [`Table`] components.
- `non_sends: NonSends` - Backing storage for `!Send` data.

**Methods:**

- `fn prepare_component(self: & mut Self, id: ComponentId, component: &ComponentInfo)` - ensures that the component has its necessary storage initialize.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



