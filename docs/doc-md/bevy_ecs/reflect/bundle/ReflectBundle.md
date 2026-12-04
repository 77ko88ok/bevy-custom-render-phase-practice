**bevy_ecs > reflect > bundle > ReflectBundle**

# Module: reflect::bundle::ReflectBundle

## Contents

**Functions**

- [`apply`](#apply) - Uses reflection to set the value of this [`Bundle`] type in the entity to the given value.
- [`apply_or_insert_mapped`](#apply_or_insert_mapped) - Uses reflection to set the value of this [`Bundle`] type in the entity to the given value or insert a new one if it does not exist.
- [`insert`](#insert) - Insert a reflected [`Bundle`] into the entity like [`insert()`](EntityWorldMut::insert).
- [`remove`](#remove) - Removes this [`Bundle`] type from the entity. Does nothing if it doesn't exist.
- [`take`](#take) - Removes all components in the [`Bundle`] from the entity and returns their previous values.

---

## bevy_ecs::reflect::bundle::ReflectBundle::apply

*Function*

Uses reflection to set the value of this [`Bundle`] type in the entity to the given value.

# Panics

Panics if there is no [`Bundle`] of the given type.

```rust
fn apply<'a, impl Into<EntityMut<'a>>>(self: &Self, entity: impl Trait, bundle: &dyn PartialReflect, registry: &TypeRegistry)
```



## bevy_ecs::reflect::bundle::ReflectBundle::apply_or_insert_mapped

*Function*

Uses reflection to set the value of this [`Bundle`] type in the entity to the given value or insert a new one if it does not exist.

```rust
fn apply_or_insert_mapped(self: &Self, entity: & mut EntityWorldMut, bundle: &dyn PartialReflect, registry: &TypeRegistry, mapper: & mut dyn EntityMapper, relationship_hook_mode: RelationshipHookMode)
```



## bevy_ecs::reflect::bundle::ReflectBundle::insert

*Function*

Insert a reflected [`Bundle`] into the entity like [`insert()`](EntityWorldMut::insert).

```rust
fn insert(self: &Self, entity: & mut EntityWorldMut, bundle: &dyn PartialReflect, registry: &TypeRegistry)
```



## bevy_ecs::reflect::bundle::ReflectBundle::remove

*Function*

Removes this [`Bundle`] type from the entity. Does nothing if it doesn't exist.

```rust
fn remove(self: &Self, entity: & mut EntityWorldMut) -> &ReflectBundle
```



## bevy_ecs::reflect::bundle::ReflectBundle::take

*Function*

Removes all components in the [`Bundle`] from the entity and returns their previous values.

**Note:** If the entity does not have every component in the bundle, this method will not remove any of them.

```rust
fn take(self: &Self, entity: & mut EntityWorldMut) -> Option<Box<dyn Reflect>>
```



