**bevy_ecs > reflect > map_entities**

# Module: reflect::map_entities

## Contents

**Structs**

- [`ReflectMapEntities`](#reflectmapentities) - For a specific type of value, this maps any fields with values of type [`Entity`] to a new world.

---

## bevy_ecs::reflect::map_entities::ReflectMapEntities

*Struct*

For a specific type of value, this maps any fields with values of type [`Entity`] to a new world.

Since a given `Entity` ID is only valid for the world it came from, when performing deserialization
any stored IDs need to be re-allocated in the destination world.

See [`EntityMapper`] and [`MapEntities`] for more information.

[`Entity`]: crate::entity::Entity
[`EntityMapper`]: crate::entity::EntityMapper

**Methods:**

- `fn map_entities(self: &Self, reflected: & mut dyn PartialReflect, mapper: & mut dyn EntityMapper)` - A general method for remapping entities in a reflected value via an [`EntityMapper`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



