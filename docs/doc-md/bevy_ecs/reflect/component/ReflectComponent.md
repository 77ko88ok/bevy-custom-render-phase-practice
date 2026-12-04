**bevy_ecs > reflect > component > ReflectComponent**

# Module: reflect::component::ReflectComponent

## Contents

**Functions**

- [`apply`](#apply) - Uses reflection to set the value of this [`Component`] type in the entity to the given value.
- [`apply_or_insert_mapped`](#apply_or_insert_mapped) - Uses reflection to set the value of this [`Component`] type in the entity to the given value or insert a new one if it does not exist.
- [`contains`](#contains) - Returns whether entity contains this [`Component`]
- [`copy`](#copy) - Gets the value of this [`Component`] type from entity from `source_world` and [applies](Self::apply()) it to the value of this [`Component`] type in entity in `destination_world`.
- [`insert`](#insert) - Insert a reflected [`Component`] into the entity like [`insert()`](EntityWorldMut::insert).
- [`map_entities`](#map_entities) - Calls a dynamic version of [`Component::map_entities`].
- [`new`](#new) - Create a custom implementation of [`ReflectComponent`].
- [`reflect`](#reflect) - Gets the value of this [`Component`] type from the entity as a reflected reference.
- [`reflect_mut`](#reflect_mut) - Gets the value of this [`Component`] type from the entity as a mutable reflected reference.
- [`reflect_unchecked_mut`](#reflect_unchecked_mut) - # Safety
- [`register_component`](#register_component) - Register the type of this [`Component`] in [`World`], returning its [`ComponentId`].
- [`remove`](#remove) - Removes this [`Component`] type from the entity. Does nothing if it doesn't exist.
- [`take`](#take) - Removes this [`Component`] from the entity and returns its previous value.

---

## bevy_ecs::reflect::component::ReflectComponent::apply

*Function*

Uses reflection to set the value of this [`Component`] type in the entity to the given value.

# Panics

Panics if there is no [`Component`] of the given type.

Will also panic if [`Component`] is immutable.

```rust
fn apply<'a, impl Into<EntityMut<'a>>>(self: &Self, entity: impl Trait, component: &dyn PartialReflect)
```



## bevy_ecs::reflect::component::ReflectComponent::apply_or_insert_mapped

*Function*

Uses reflection to set the value of this [`Component`] type in the entity to the given value or insert a new one if it does not exist.

# Panics

Panics if [`Component`] is immutable.

```rust
fn apply_or_insert_mapped(self: &Self, entity: & mut EntityWorldMut, component: &dyn PartialReflect, registry: &TypeRegistry, map: & mut dyn EntityMapper, relationship_hook_mode: RelationshipHookMode)
```



## bevy_ecs::reflect::component::ReflectComponent::contains

*Function*

Returns whether entity contains this [`Component`]

```rust
fn contains<'w, 's, impl Into<FilteredEntityRef<'w, 's>>>(self: &Self, entity: impl Trait) -> bool
```



## bevy_ecs::reflect::component::ReflectComponent::copy

*Function*

Gets the value of this [`Component`] type from entity from `source_world` and [applies](Self::apply()) it to the value of this [`Component`] type in entity in `destination_world`.

# Panics

Panics if there is no [`Component`] of the given type or either entity does not exist.

```rust
fn copy(self: &Self, source_world: &World, destination_world: & mut World, source_entity: Entity, destination_entity: Entity, registry: &TypeRegistry)
```



## bevy_ecs::reflect::component::ReflectComponent::insert

*Function*

Insert a reflected [`Component`] into the entity like [`insert()`](EntityWorldMut::insert).

```rust
fn insert(self: &Self, entity: & mut EntityWorldMut, component: &dyn PartialReflect, registry: &TypeRegistry)
```



## bevy_ecs::reflect::component::ReflectComponent::map_entities

*Function*

Calls a dynamic version of [`Component::map_entities`].

```rust
fn map_entities(self: &Self, component: & mut dyn Reflect, func: & mut dyn EntityMapper)
```



## bevy_ecs::reflect::component::ReflectComponent::new

*Function*

Create a custom implementation of [`ReflectComponent`].

This is an advanced feature,
useful for scripting implementations,
that should not be used by most users
unless you know what you are doing.

Usually you should derive [`Reflect`] and add the `#[reflect(Component)]` component
to generate a [`ReflectComponent`] implementation automatically.

See [`ReflectComponentFns`] for more information.

```rust
fn new(fns: ReflectComponentFns) -> Self
```



## bevy_ecs::reflect::component::ReflectComponent::reflect

*Function*

Gets the value of this [`Component`] type from the entity as a reflected reference.

```rust
fn reflect<'w, 's, impl Into<FilteredEntityRef<'w, 's>>>(self: &Self, entity: impl Trait) -> Option<&'w dyn Reflect>
```



## bevy_ecs::reflect::component::ReflectComponent::reflect_mut

*Function*

Gets the value of this [`Component`] type from the entity as a mutable reflected reference.

# Panics

Panics if [`Component`] is immutable.

```rust
fn reflect_mut<'w, 's, impl Into<FilteredEntityMut<'w, 's>>>(self: &Self, entity: impl Trait) -> Option<Mut<'w, dyn Reflect>>
```



## bevy_ecs::reflect::component::ReflectComponent::reflect_unchecked_mut

*Function*

# Safety
This method does not prevent you from having two mutable pointers to the same data,
violating Rust's aliasing rules. To avoid this:
* Only call this method with a [`UnsafeEntityCell`] that may be used to mutably access the component on the entity `entity`
* Don't call this method more than once in the same scope for a given [`Component`].

# Panics

Panics if [`Component`] is immutable.

```rust
fn reflect_unchecked_mut<'a>(self: &Self, entity: UnsafeEntityCell<'a>) -> Option<Mut<'a, dyn Reflect>>
```



## bevy_ecs::reflect::component::ReflectComponent::register_component

*Function*

Register the type of this [`Component`] in [`World`], returning its [`ComponentId`].

```rust
fn register_component(self: &Self, world: & mut World) -> ComponentId
```



## bevy_ecs::reflect::component::ReflectComponent::remove

*Function*

Removes this [`Component`] type from the entity. Does nothing if it doesn't exist.

```rust
fn remove(self: &Self, entity: & mut EntityWorldMut)
```



## bevy_ecs::reflect::component::ReflectComponent::take

*Function*

Removes this [`Component`] from the entity and returns its previous value.

```rust
fn take(self: &Self, entity: & mut EntityWorldMut) -> Option<Box<dyn Reflect>>
```



