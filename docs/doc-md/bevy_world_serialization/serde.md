**bevy_world_serialization > serde**

# Module: serde

## Contents

**Structs**

- [`DynamicWorldSerializer`](#dynamicworldserializer) - Serializer for a [`DynamicWorld`].
- [`EntitiesSerializer`](#entitiesserializer) - Handles serialization of multiple entities as a map of entity id to serialized entity.
- [`EntitySerializer`](#entityserializer) - Handles entity serialization as a map of component type to component value.
- [`WorldDeserializer`](#worlddeserializer) - Handles world deserialization.
- [`WorldEntitiesDeserializer`](#worldentitiesdeserializer) - Handles deserialization for a collection of entities.
- [`WorldEntityDeserializer`](#worldentitydeserializer) - Handle deserialization of an entity and its components.
- [`WorldMapDeserializer`](#worldmapdeserializer) - Handles deserialization of a sequence of values with unique types.
- [`WorldMapSerializer`](#worldmapserializer) - Handles serializing a list of values with a unique type as a map of type to value.

**Constants**

- [`ENTITY_FIELD_COMPONENTS`](#entity_field_components) - Name of the serialized component field in an entity struct.
- [`ENTITY_STRUCT`](#entity_struct) - Name of the serialized entity struct type.
- [`WORLD_ENTITIES`](#world_entities) - Name of the serialized entities field in a world struct.
- [`WORLD_RESOURCES`](#world_resources) - Name of the serialized resources field in a world struct.
- [`WORLD_STRUCT`](#world_struct) - Name of the serialized world struct type.

---

## bevy_world_serialization::serde::DynamicWorldSerializer

*Struct*

Serializer for a [`DynamicWorld`].

Helper object defining Bevy's serialize format for a [`DynamicWorld`] and implementing
the [`Serialize`] trait for use with Serde.

# Example

```
# use bevy_ecs::prelude::*;
# use bevy_world_serialization::{DynamicWorld, serde::DynamicWorldSerializer};
# let mut world = World::default();
# world.insert_resource(AppTypeRegistry::default());
// Get the type registry
let registry = world.resource::<AppTypeRegistry>();
let registry = registry.read();

// Get a DynamicWorld to serialize, for example from the World itself
let dynamic_world = DynamicWorld::from_world(&world);

// Create a serializer for that DynamicWorld, using the associated TypeRegistry
let serializer = DynamicWorldSerializer::new(&dynamic_world, &registry);

// Serialize through any serde-compatible Serializer
let ron_string = ron::ser::to_string(&serializer);
```

**Generic Parameters:**
- 'a

**Fields:**
- `world: &'a crate::DynamicWorld` - The dynamic world to serialize.
- `registry: &'a bevy_reflect::TypeRegistry` - The type registry containing the types present in the dynamic world.

**Methods:**

- `fn new(world: &'a DynamicWorld, registry: &'a TypeRegistry) -> Self` - Create a new serializer from a [`DynamicWorld`] and an associated [`TypeRegistry`].

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## bevy_world_serialization::serde::ENTITY_FIELD_COMPONENTS

*Constant*: `&str`

Name of the serialized component field in an entity struct.



## bevy_world_serialization::serde::ENTITY_STRUCT

*Constant*: `&str`

Name of the serialized entity struct type.



## bevy_world_serialization::serde::EntitiesSerializer

*Struct*

Handles serialization of multiple entities as a map of entity id to serialized entity.

**Generic Parameters:**
- 'a

**Fields:**
- `entities: &'a [crate::DynamicEntity]` - The entities to serialize.
- `registry: &'a bevy_reflect::TypeRegistry` - Type registry in which the component types used by the entities are registered.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## bevy_world_serialization::serde::EntitySerializer

*Struct*

Handles entity serialization as a map of component type to component value.

**Generic Parameters:**
- 'a

**Fields:**
- `entity: &'a crate::DynamicEntity` - The entity to serialize.
- `registry: &'a bevy_reflect::TypeRegistry` - Type registry in which the component types used by the entity are registered.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## bevy_world_serialization::serde::WORLD_ENTITIES

*Constant*: `&str`

Name of the serialized entities field in a world struct.



## bevy_world_serialization::serde::WORLD_RESOURCES

*Constant*: `&str`

Name of the serialized resources field in a world struct.



## bevy_world_serialization::serde::WORLD_STRUCT

*Constant*: `&str`

Name of the serialized world struct type.



## bevy_world_serialization::serde::WorldDeserializer

*Struct*

Handles world deserialization.

**Generic Parameters:**
- 'a

**Fields:**
- `type_registry: &'a bevy_reflect::TypeRegistry` - Type registry in which the components and resources types used in the world to deserialize are registered.
- `load_from_path: &'a  mut dyn LoadFromPath` - The [`LoadFromPath`] implementation allowing us to deserialize asset handles.

**Trait Implementations:**

- **DeserializeSeed**
  - `fn deserialize<D>(self: Self, deserializer: D) -> Result<<Self as >::Value, <D as >::Error>`



## bevy_world_serialization::serde::WorldEntitiesDeserializer

*Struct*

Handles deserialization for a collection of entities.

**Generic Parameters:**
- 'a

**Fields:**
- `type_registry: &'a bevy_reflect::TypeRegistry` - Type registry in which the component types used by the entities to deserialize are registered.
- `load_from_path: &'a  mut dyn LoadFromPath` - The [`LoadFromPath`] implementation allowing us to deserialize asset handles.

**Trait Implementations:**

- **DeserializeSeed**
  - `fn deserialize<D>(self: Self, deserializer: D) -> Result<<Self as >::Value, <D as >::Error>`



## bevy_world_serialization::serde::WorldEntityDeserializer

*Struct*

Handle deserialization of an entity and its components.

**Generic Parameters:**
- 'a

**Fields:**
- `entity: bevy_ecs::entity::Entity` - Id of the deserialized entity.
- `type_registry: &'a bevy_reflect::TypeRegistry` - Type registry in which the component types used by the entity to deserialize are registered.
- `load_from_path: &'a  mut dyn LoadFromPath` - The [`LoadFromPath`] implementation allowing us to deserialize asset handles.

**Trait Implementations:**

- **DeserializeSeed**
  - `fn deserialize<D>(self: Self, deserializer: D) -> Result<<Self as >::Value, <D as >::Error>`



## bevy_world_serialization::serde::WorldMapDeserializer

*Struct*

Handles deserialization of a sequence of values with unique types.

**Generic Parameters:**
- 'a

**Fields:**
- `registry: &'a bevy_reflect::TypeRegistry` - Type registry in which the types of the values to deserialize are registered.
- `load_from_path: &'a  mut dyn LoadFromPath` - The [`LoadFromPath`] implementation allowing us to deserialize asset handles.

**Trait Implementations:**

- **DeserializeSeed**
  - `fn deserialize<D>(self: Self, deserializer: D) -> Result<<Self as >::Value, <D as >::Error>`



## bevy_world_serialization::serde::WorldMapSerializer

*Struct*

Handles serializing a list of values with a unique type as a map of type to value.

Used to serialize world resources in [`DynamicWorldSerializer`] and entity components in [`EntitySerializer`].
Note that having several entries of the same type in `entries` will lead to an error when using the RON format and
deserializing through [`WorldMapDeserializer`].

Note: The entries are sorted by type path before they're serialized.

**Generic Parameters:**
- 'a

**Fields:**
- `entries: &'a [Box<dyn PartialReflect>]` - List of boxed values of unique type to serialize.
- `registry: &'a bevy_reflect::TypeRegistry` - Type registry in which the types used in `entries` are registered.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



