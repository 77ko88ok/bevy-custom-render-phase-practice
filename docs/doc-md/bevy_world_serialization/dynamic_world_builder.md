**bevy_world_serialization > dynamic_world_builder**

# Module: dynamic_world_builder

## Contents

**Structs**

- [`DynamicWorldBuilder`](#dynamicworldbuilder) - A [`DynamicWorld`] builder, used to build a [`DynamicWorld`] from a [`World`] by extracting some entities and resources.

---

## bevy_world_serialization::dynamic_world_builder::DynamicWorldBuilder

*Struct*

A [`DynamicWorld`] builder, used to build a [`DynamicWorld`] from a [`World`] by extracting some entities and resources.

# Component Extraction

By default, all components registered with [`ReflectComponent`] type data in a world's [`AppTypeRegistry`] will be extracted.
(this type data is added automatically during registration if [`Reflect`] is derived with the `#[reflect(Component)]` attribute).
This can be changed by [specifying a filter](DynamicWorldBuilder::with_component_filter) or by explicitly
[allowing](DynamicWorldBuilder::allow_component)/[denying](DynamicWorldBuilder::deny_component) certain components.

Extraction happens immediately and uses the filter as it exists during the time of extraction.

# Resource Extraction

By default, all resources registered with [`ReflectResource`] type data in a world's [`AppTypeRegistry`] will be extracted.
(this type data is added automatically during registration if [`Reflect`] is derived with the `#[reflect(Resource)]` attribute).
This can be changed by [specifying a filter](DynamicWorldBuilder::with_resource_filter) or by explicitly
[allowing](DynamicWorldBuilder::allow_resource)/[denying](DynamicWorldBuilder::deny_resource) certain resources.

Extraction happens immediately and uses the filter as it exists during the time of extraction.

# Entity Order

Extracted entities will always be stored in ascending order based on their [index](Entity::index).
This means that inserting `Entity(1v0)` then `Entity(0v0)` will always result in the entities
being ordered as `[Entity(0v0), Entity(1v0)]`.

# Example
```
# use bevy_world_serialization::DynamicWorldBuilder;
# use bevy_ecs::reflect::AppTypeRegistry;
# use bevy_ecs::{
#     component::Component, prelude::Entity, query::With, reflect::ReflectComponent, world::World,
# };
# use bevy_reflect::Reflect;
# #[derive(Component, Reflect, Default, Eq, PartialEq, Debug)]
# #[reflect(Component)]
# struct ComponentA;
# let mut world = World::default();
# world.init_resource::<AppTypeRegistry>();
# let entity = world.spawn(ComponentA).id();
let type_registry = world.resource::<AppTypeRegistry>().read();
let dynamic_world = DynamicWorldBuilder::from_world(&world, &type_registry)
    .extract_entity(entity)
    .build();
```

[`AppTypeRegistry`]: bevy_ecs::reflect::AppTypeRegistry
[`Reflect`]: bevy_reflect::Reflect

**Generic Parameters:**
- 'w

**Methods:**

- `fn from_world(world: &'w World, type_registry: &'w TypeRegistry) -> Self` - Prepare a builder that will extract entities and their component from the given [`World`].
- `fn with_component_filter(self: Self, filter: WorldFilter) -> Self` - Specify a custom component [`WorldFilter`] to be used with this builder.
- `fn with_resource_filter(self: Self, filter: WorldFilter) -> Self` - Specify a custom resource [`WorldFilter`] to be used with this builder.
- `fn allow_all(self: Self) -> Self` - Updates the filter to allow all component and resource types.
- `fn deny_all(self: Self) -> Self` - Updates the filter to deny all component and resource types.
- `fn allow_component<T>(self: Self) -> Self` - Allows the given component type, `T`, to be included in the dynamic world.
- `fn deny_component<T>(self: Self) -> Self` - Denies the given component type, `T`, from being included in the dynamic world.
- `fn allow_all_components(self: Self) -> Self` - Updates the filter to allow all component types.
- `fn deny_all_components(self: Self) -> Self` - Updates the filter to deny all component types.
- `fn allow_resource<T>(self: Self) -> Self` - Allows the given resource type, `T`, to be included in the dynamic world.
- `fn deny_resource<T>(self: Self) -> Self` - Denies the given resource type, `T`, from being included in the dynamic world.
- `fn allow_all_resources(self: Self) -> Self` - Updates the filter to allow all resource types.
- `fn deny_all_resources(self: Self) -> Self` - Updates the filter to deny all resource types.
- `fn build(self: Self) -> DynamicWorld` - Consume the builder, producing a [`DynamicWorld`].
- `fn extract_entity(self: Self, entity: Entity) -> Self` - Extract one entity from the builder's [`World`].
- `fn remove_empty_entities(self: Self) -> Self` - Despawns all entities with no components.
- `fn extract_entities<impl Iterator<Item = Entity>>(self: Self, entities: impl Trait) -> Self` - Extract entities from the builder's [`World`].
- `fn extract_resources(self: Self) -> Self` - Extract resources from the builder's [`World`].



