**bevy_world_serialization > dynamic_world**

# Module: dynamic_world

## Contents

**Structs**

- [`DynamicEntity`](#dynamicentity) - A reflection-powered serializable representation of an entity and its components.
- [`DynamicWorld`](#dynamicworld) - A collection of serializable resources and dynamic entities.

**Functions**

- [`serialize_ron`](#serialize_ron) - Serialize a given Rust data structure into rust object notation (ron).

---

## bevy_world_serialization::dynamic_world::DynamicEntity

*Struct*

A reflection-powered serializable representation of an entity and its components.

**Fields:**
- `entity: bevy_ecs::Entity` - The identifier of the entity, unique within a [`DynamicWorld`] (and the world it may have been generated from).
- `components: Vec<Box<dyn PartialReflect>>` - A vector of boxed components that belong to the given entity and



## bevy_world_serialization::dynamic_world::DynamicWorld

*Struct*

A collection of serializable resources and dynamic entities.

Each dynamic entity in the collection contains its own run-time defined set of components.
To spawn a dynamic world, you can use either:
* [`WorldInstanceSpawner::spawn_dynamic`](crate::WorldInstanceSpawner::spawn_dynamic)
* adding the [`DynamicWorldRoot`](crate::components::DynamicWorldRoot) component to an entity.
* using the [`DynamicWorldBuilder`] to construct a `DynamicWorld` from `World`.

**Fields:**
- `resources: Vec<Box<dyn PartialReflect>>` - Resources stored in the dynamic world.
- `entities: Vec<DynamicEntity>` - Entities contained in the dynamic world.

**Methods:**

- `fn from_world_asset(world: &WorldAsset, type_registry: &TypeRegistry) -> Self` - Create a new dynamic world from a given world.
- `fn from_world(world: &World) -> Self` - Create a new dynamic world from a given world.
- `fn from_world_with(world: &World, type_registry: &TypeRegistry) -> Self` - Create a new dynamic world from a given world.
- `fn write_to_world_with(self: &Self, world: & mut World, entity_map: & mut EntityHashMap<Entity>, type_registry: &TypeRegistry) -> Result<(), WorldInstanceSpawnError>` - Write the resources, the dynamic entities, and their corresponding components to the given world.
- `fn write_to_world(self: &Self, world: & mut World, entity_map: & mut EntityHashMap<Entity>) -> Result<(), WorldInstanceSpawnError>` - Write the resources, the dynamic entities, and their corresponding components to the given world.
- `fn serialize(self: &Self, registry: &TypeRegistry) -> Result<String, ron::Error>` - Serialize this dynamic world into the serialized Bevy world format (`.scn` / `.scn.ron`).

**Traits:** Asset

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`



## bevy_world_serialization::dynamic_world::serialize_ron

*Function*

Serialize a given Rust data structure into rust object notation (ron).

```rust
fn serialize_ron<S>(serialize: S) -> Result<String, ron::Error>
```



