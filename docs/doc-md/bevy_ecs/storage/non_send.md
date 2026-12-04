**bevy_ecs > storage > non_send**

# Module: storage::non_send

## Contents

**Structs**

- [`NonSendData`](#nonsenddata) - The type-erased backing storage and metadata for one instance of non send data within a [`World`].
- [`NonSends`](#nonsends) - The backing store for all non send data stored in the [`World`].

---

## bevy_ecs::storage::non_send::NonSendData

*Struct*

The type-erased backing storage and metadata for one instance of non send data within a [`World`].

Values of this type will panic if dropped from a different thread.

[`World`]: crate::world::World

**Methods:**

- `fn is_present(self: &Self) -> bool` - Returns true if the data is populated.
- `fn get_data(self: &Self) -> Option<Ptr>` - Returns a reference to the data, if it exists.
- `fn get_ticks(self: &Self) -> Option<ComponentTicks>` - Returns a reference to the data's change ticks, if it exists.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_ecs::storage::non_send::NonSends

*Struct*

The backing store for all non send data stored in the [`World`].

[`World`]: crate::world::World

**Methods:**

- `fn len(self: &Self) -> usize` - The total amount of `!Send` data stored in the [`World`]
- `fn iter(self: &Self) -> impl Trait` - Iterate over all non send data that have been initialized, i.e. given a [`ComponentId`]
- `fn is_empty(self: &Self) -> bool` - Returns true if there is no `!Send` data stored in the [`World`],
- `fn get(self: &Self, component_id: ComponentId) -> Option<&NonSendData>` - Gets read-only access to some `!Send` data, if it exists.
- `fn clear(self: & mut Self)` - Clears all non send data.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



