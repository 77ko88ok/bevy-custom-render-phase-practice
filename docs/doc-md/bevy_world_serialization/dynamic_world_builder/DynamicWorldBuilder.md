**bevy_world_serialization > dynamic_world_builder > DynamicWorldBuilder**

# Module: dynamic_world_builder::DynamicWorldBuilder

## Contents

**Functions**

- [`allow_component`](#allow_component) - Allows the given component type, `T`, to be included in the dynamic world.
- [`allow_resource`](#allow_resource) - Allows the given resource type, `T`, to be included in the dynamic world.
- [`deny_component`](#deny_component) - Denies the given component type, `T`, from being included in the dynamic world.
- [`deny_resource`](#deny_resource) - Denies the given resource type, `T`, from being included in the dynamic world.
- [`remove_empty_entities`](#remove_empty_entities) - Despawns all entities with no components.
- [`with_component_filter`](#with_component_filter) - Specify a custom component [`WorldFilter`] to be used with this builder.
- [`with_resource_filter`](#with_resource_filter) - Specify a custom resource [`WorldFilter`] to be used with this builder.

---

## bevy_world_serialization::dynamic_world_builder::DynamicWorldBuilder::allow_component

*Function*

Allows the given component type, `T`, to be included in the dynamic world.

This method may be called multiple times for any number of components.

This is the inverse of [`deny_component`](Self::deny_component).
If `T` has already been denied, then it will be removed from the denylist.

```rust
fn allow_component<T>(self: Self) -> Self
```



## bevy_world_serialization::dynamic_world_builder::DynamicWorldBuilder::allow_resource

*Function*

Allows the given resource type, `T`, to be included in the dynamic world.

This method may be called multiple times for any number of resources.

This is the inverse of [`deny_resource`](Self::deny_resource).
If `T` has already been denied, then it will be removed from the denylist.

```rust
fn allow_resource<T>(self: Self) -> Self
```



## bevy_world_serialization::dynamic_world_builder::DynamicWorldBuilder::deny_component

*Function*

Denies the given component type, `T`, from being included in the dynamic world.

This method may be called multiple times for any number of components.

This is the inverse of [`allow_component`](Self::allow_component).
If `T` has already been allowed, then it will be removed from the allowlist.

```rust
fn deny_component<T>(self: Self) -> Self
```



## bevy_world_serialization::dynamic_world_builder::DynamicWorldBuilder::deny_resource

*Function*

Denies the given resource type, `T`, from being included in the dynamic world.

This method may be called multiple times for any number of resources.

This is the inverse of [`allow_resource`](Self::allow_resource).
If `T` has already been allowed, then it will be removed from the allowlist.

```rust
fn deny_resource<T>(self: Self) -> Self
```



## bevy_world_serialization::dynamic_world_builder::DynamicWorldBuilder::remove_empty_entities

*Function*

Despawns all entities with no components.

These were likely created because none of their components were present in the provided type registry upon extraction.

```rust
fn remove_empty_entities(self: Self) -> Self
```



## bevy_world_serialization::dynamic_world_builder::DynamicWorldBuilder::with_component_filter

*Function*

Specify a custom component [`WorldFilter`] to be used with this builder.

```rust
fn with_component_filter(self: Self, filter: WorldFilter) -> Self
```



## bevy_world_serialization::dynamic_world_builder::DynamicWorldBuilder::with_resource_filter

*Function*

Specify a custom resource [`WorldFilter`] to be used with this builder.

```rust
fn with_resource_filter(self: Self, filter: WorldFilter) -> Self
```



