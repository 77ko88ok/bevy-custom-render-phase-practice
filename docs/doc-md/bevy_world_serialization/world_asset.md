**bevy_world_serialization > world_asset**

# Module: world_asset

## Contents

**Structs**

- [`WorldAsset`](#worldasset) - A composition of [`World`] objects.

---

## bevy_world_serialization::world_asset::WorldAsset

*Struct*

A composition of [`World`] objects.

To spawn a [`WorldAsset`], you can use either:
* [`WorldInstanceSpawner::spawn`](crate::WorldInstanceSpawner::spawn)
* adding the [`WorldAssetRoot`](crate::components::WorldAssetRoot) component to an entity.

**Fields:**
- `world: bevy_ecs::world::World` - The world, containing its entities and resources.

**Methods:**

- `fn new(world: World) -> Self` - Creates a new [`WorldAsset`] with the given world.
- `fn from_dynamic_world(dynamic_world: &DynamicWorld, type_registry: &TypeRegistry) -> Result<WorldAsset, WorldInstanceSpawnError>` - Create a new [`WorldAsset`] from a given dynamic world.
- `fn clone_with(self: &Self, type_registry: &AppTypeRegistry) -> Result<WorldAsset, WorldInstanceSpawnError>` - Clone the [`WorldAsset`].
- `fn write_to_world_with(self: &Self, world: & mut World, entity_map: & mut EntityHashMap<Entity>, type_registry: &AppTypeRegistry) -> Result<(), WorldInstanceSpawnError>` - Write the entities and their corresponding components to the given world.

**Traits:** Asset

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`



