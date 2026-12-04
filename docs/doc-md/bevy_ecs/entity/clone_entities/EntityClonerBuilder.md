**bevy_ecs > entity > clone_entities > EntityClonerBuilder**

# Module: entity::clone_entities::EntityClonerBuilder

## Contents

**Functions**

- [`allow`](#allow) - Adds all components of the bundle to the list of components to clone.
- [`clone_entity`](#clone_entity) - Internally calls [`EntityCloner::clone_entity`] on the builder's [`World`].
- [`deny`](#deny) - Disallows all components of the bundle from being cloned.
- [`linked_cloning`](#linked_cloning) - When true this cloner will be configured to clone entities referenced in cloned components via [`RelationshipTarget::LINKED_SPAWN`](crate::relationship::RelationshipTarget::LINKED_SPAWN).
- [`move_components`](#move_components) - Sets whether the cloner should remove any components that were cloned,
- [`override_clone_behavior`](#override_clone_behavior) - Overrides the [`ComponentCloneBehavior`] for a component in this builder.
- [`with_default_clone_fn`](#with_default_clone_fn) - Sets the default clone function to use.
- [`without_required_by_components`](#without_required_by_components) - By default, any components denied through the filter will automatically
- [`without_required_components`](#without_required_components) - By default, any components allowed through the filter will automatically

---

## bevy_ecs::entity::clone_entities::EntityClonerBuilder::allow

*Function*

Adds all components of the bundle to the list of components to clone.

If component `A` is allowed here and requires component `B`, then `B`
is allowed as well. See [`Self::without_required_components`]
to alter this behavior.

```rust
fn allow<T>(self: & mut Self) -> & mut Self
```



## bevy_ecs::entity::clone_entities::EntityClonerBuilder::clone_entity

*Function*

Internally calls [`EntityCloner::clone_entity`] on the builder's [`World`].

```rust
fn clone_entity(self: & mut Self, source: Entity, target: Entity) -> & mut Self
```



## bevy_ecs::entity::clone_entities::EntityClonerBuilder::deny

*Function*

Disallows all components of the bundle from being cloned.

If component `A` is denied here and component `B` requires `A`, then `A`
is denied as well. See [`Self::without_required_by_components`] to alter
this behavior.

```rust
fn deny<T>(self: & mut Self) -> & mut Self
```



## bevy_ecs::entity::clone_entities::EntityClonerBuilder::linked_cloning

*Function*

When true this cloner will be configured to clone entities referenced in cloned components via [`RelationshipTarget::LINKED_SPAWN`](crate::relationship::RelationshipTarget::LINKED_SPAWN).
This will produce "deep" / recursive clones of relationship trees that have "linked spawn".

```rust
fn linked_cloning(self: & mut Self, linked_cloning: bool) -> & mut Self
```



## bevy_ecs::entity::clone_entities::EntityClonerBuilder::move_components

*Function*

Sets whether the cloner should remove any components that were cloned,
effectively moving them from the source entity to the target.

This is disabled by default.

The setting only applies to components that are allowed through the filter
at the time [`EntityClonerBuilder::clone_entity`] is called.

Enabling this overrides any custom function set with [`EntityClonerBuilder::with_default_clone_fn`].

```rust
fn move_components(self: & mut Self, enable: bool) -> & mut Self
```



## bevy_ecs::entity::clone_entities::EntityClonerBuilder::override_clone_behavior

*Function*

Overrides the [`ComponentCloneBehavior`] for a component in this builder.
This handler will be used to clone the component instead of the global one defined by the [`EntityCloner`].

See [Clone Behaviors section of `EntityCloner`](EntityCloner#clone-behaviors) to understand how this affects handler priority.

```rust
fn override_clone_behavior<T>(self: & mut Self, clone_behavior: ComponentCloneBehavior) -> & mut Self
```



## bevy_ecs::entity::clone_entities::EntityClonerBuilder::with_default_clone_fn

*Function*

Sets the default clone function to use.

Will be overridden if [`EntityClonerBuilder::move_components`] is enabled.

```rust
fn with_default_clone_fn(self: & mut Self, clone_fn: ComponentCloneFn) -> & mut Self
```



## bevy_ecs::entity::clone_entities::EntityClonerBuilder::without_required_by_components

*Function*

By default, any components denied through the filter will automatically
deny all of components they are required by too.

This method allows for a scoped mode where any changes to the filter
will not involve these requiring components.

If component `A` is denied in the `builder` closure here and component `B`
requires `A`, then `A` will be inserted with the value defined in `B`'s
[`Component` derive](https://docs.rs/bevy/latest/bevy/ecs/component/trait.Component.html#required-components).
This assumes `A` is missing yet at the target entity.

```rust
fn without_required_by_components<impl FnOnce(&mut Self)>(self: & mut Self, builder: impl Trait) -> & mut Self
```



## bevy_ecs::entity::clone_entities::EntityClonerBuilder::without_required_components

*Function*

By default, any components allowed through the filter will automatically
allow all of their required components.

This method allows for a scoped mode where any changes to the filter
will not involve required components.

If component `A` is allowed in the `builder` closure here and requires
component `B`, then `B` will be inserted with the value defined in `A`'s
[`Component` derive](https://docs.rs/bevy/latest/bevy/ecs/component/trait.Component.html#required-components).
This assumes `B` is missing yet at the target entity.

```rust
fn without_required_components<impl FnOnce(&mut Self)>(self: & mut Self, builder: impl Trait) -> & mut Self
```



