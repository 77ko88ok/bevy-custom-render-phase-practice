**bevy_ecs > entity > map_entities**

# Module: entity::map_entities

## Contents

**Structs**

- [`SceneEntityMapper`](#sceneentitymapper) - A wrapper for [`EntityHashMap<Entity>`], augmenting it with the ability to allocate new [`Entity`] references in a destination

**Traits**

- [`EntityMapper`](#entitymapper) - An implementor of this trait knows how to map an [`Entity`] into another [`Entity`].
- [`MapEntities`](#mapentities) - Operation to map all contained [`Entity`] fields in a type to new values.

---

## bevy_ecs::entity::map_entities::EntityMapper

*Trait*

An implementor of this trait knows how to map an [`Entity`] into another [`Entity`].

Usually this is done by using an [`EntityHashMap<Entity>`] to map source entities
(mapper inputs) to the current world's entities (mapper outputs).

More generally, this can be used to map [`Entity`] references between any two [`Worlds`](World).

This is used by [`MapEntities`] implementers.

## Example

```
# use bevy_ecs::entity::{Entity, EntityMapper};
# use bevy_ecs::entity::EntityHashMap;
#
pub struct SimpleEntityMapper {
  map: EntityHashMap<Entity>,
}

// Example implementation of EntityMapper where we map an entity to another entity if it exists
// in the underlying `EntityHashMap`, otherwise we just return the original entity.
impl EntityMapper for SimpleEntityMapper {
    fn get_mapped(&mut self, entity: Entity) -> Entity {
        self.map.get(&entity).copied().unwrap_or(entity)
    }

    fn set_mapped(&mut self, source: Entity, target: Entity) {
        self.map.insert(source, target);
    }
}
```

**Methods:**

- `get_mapped`: Returns the "target" entity that maps to the given `source`.
- `set_mapped`: Maps the `target` entity to the given `source`. For some implementations this might not actually determine the result



## bevy_ecs::entity::map_entities::MapEntities

*Trait*

Operation to map all contained [`Entity`] fields in a type to new values.

As entity IDs are valid only for the [`World`] they're sourced from, using [`Entity`]
as references in components copied from another world will be invalid. This trait
allows defining custom mappings for these references via [`EntityMappers`](EntityMapper), which
inject the entity mapping strategy between your `MapEntities` type and the current world
(usually by using an [`EntityHashMap<Entity>`] between source entities and entities in the
current world).

Components use [`Component::map_entities`](crate::component::Component::map_entities) to map
entities in the context of scenes and entity cloning, which generally uses [`MapEntities`] internally
to map each field (see those docs for usage).

## Example

```
use bevy_ecs::prelude::*;
use bevy_ecs::entity::MapEntities;

#[derive(Component)]
struct Spring {
    a: Entity,
    b: Entity,
}

impl MapEntities for Spring {
    fn map_entities<M: EntityMapper>(&mut self, entity_mapper: &mut M) {
        self.a = entity_mapper.get_mapped(self.a);
        self.b = entity_mapper.get_mapped(self.b);
    }
}
```

**Methods:**

- `map_entities`: Updates all [`Entity`] references stored inside using `entity_mapper`.



## bevy_ecs::entity::map_entities::SceneEntityMapper

*Struct*

A wrapper for [`EntityHashMap<Entity>`], augmenting it with the ability to allocate new [`Entity`] references in a destination
world. These newly allocated references are guaranteed to never point to any living entity in that world.

References are allocated by returning increasing generations starting from an internally initialized base
[`Entity`]. After it is finished being used, this entity is despawned and the requisite number of generations reserved.

**Generic Parameters:**
- 'm

**Methods:**

- `fn get_map(self: &'m Self) -> &'m EntityHashMap<Entity>` - Gets a reference to the underlying [`EntityHashMap<Entity>`].
- `fn get_map_mut(self: &'m  mut Self) -> &'m  mut EntityHashMap<Entity>` - Gets a mutable reference to the underlying [`EntityHashMap<Entity>`].
- `fn new(map: &'m  mut EntityHashMap<Entity>, world: &World) -> Self` - Creates a new [`SceneEntityMapper`], spawning a temporary base [`Entity`] in the provided [`World`]
- `fn finish(self: Self, world: & mut World)` - Reserves the allocated references to dead entities within the world. This frees the temporary base
- `fn world_scope<R, impl FnOnce(&mut World, &mut Self) -> R>(entity_map: &'m  mut EntityHashMap<Entity>, world: & mut World, f: impl Trait) -> R` - Creates an [`SceneEntityMapper`] from a provided [`World`] and [`EntityHashMap<Entity>`], then calls the

**Trait Implementations:**

- **EntityMapper**
  - `fn get_mapped(self: & mut Self, source: Entity) -> Entity` - Returns the corresponding mapped entity or reserves a new dead entity ID in the current world if it is absent.
  - `fn set_mapped(self: & mut Self, source: Entity, target: Entity)`



