**bevy_world_serialization > dynamic_world > DynamicWorld**

# Module: dynamic_world::DynamicWorld

## Contents

**Functions**

- [`from_world_with`](#from_world_with) - Create a new dynamic world from a given world.
- [`serialize`](#serialize) - Serialize this dynamic world into the serialized Bevy world format (`.scn` / `.scn.ron`).

---

## bevy_world_serialization::dynamic_world::DynamicWorld::from_world_with

*Function*

Create a new dynamic world from a given world.

The `type_registry` provides type information for extracting components and resources
through reflection. If the `world` is the "real" world (e.g., not a world in a [`WorldAsset`]),
the `world` will contain the registry, which can be acquired using
`world.resource::<AppTypeRegistry>().read()`. For extracting from "scene worlds", you
will need to get the type registry from the main world (you can clone the `AppTypeRegistry`
out of the world to avoid borrowing the world itself).

```rust
fn from_world_with(world: &World, type_registry: &TypeRegistry) -> Self
```



## bevy_world_serialization::dynamic_world::DynamicWorld::serialize

*Function*

Serialize this dynamic world into the serialized Bevy world format (`.scn` / `.scn.ron`).

The serialized Bevy world format is based on [Rusty Object Notation (RON)]. It describes the world
in a human-friendly format. To deserialize the format, use the [`WorldAssetLoader`].

[`WorldAssetLoader`]: crate::WorldAssetLoader
[Rusty Object Notation (RON)]: https://crates.io/crates/ron

```rust
fn serialize(self: &Self, registry: &TypeRegistry) -> Result<String, ron::Error>
```



