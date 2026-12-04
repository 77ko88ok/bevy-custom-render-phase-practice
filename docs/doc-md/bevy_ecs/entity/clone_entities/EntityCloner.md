**bevy_ecs > entity > clone_entities > EntityCloner**

# Module: entity::clone_entities::EntityCloner

## Contents

**Functions**

- [`build_opt_in`](#build_opt_in) - Returns a new [`EntityClonerBuilder`] using the given `world` with the [`OptIn`] configuration.
- [`build_opt_out`](#build_opt_out) - Returns a new [`EntityClonerBuilder`] using the given `world` with the [`OptOut`] configuration.
- [`clone_entity`](#clone_entity) - Clones and inserts components from the `source` entity into `target` entity using the stored configuration.
- [`linked_cloning`](#linked_cloning) - Returns `true` if this cloner is configured to clone entities referenced in cloned components via [`RelationshipTarget::LINKED_SPAWN`](crate::relationship::RelationshipTarget::LINKED_SPAWN).

---

## bevy_ecs::entity::clone_entities::EntityCloner::build_opt_in

*Function*

Returns a new [`EntityClonerBuilder`] using the given `world` with the [`OptIn`] configuration.

This builder tries to clone every component that was explicitly allowed from the source entity,
for example by using the [`allow`](EntityClonerBuilder<OptIn>::allow) method.

Components allowed to be cloned through this builder would also allow their required components,
which will be cloned from the source entity only if the target entity does not contain them already.
To skip adding required components see [`without_required_components`](EntityClonerBuilder<OptIn>::without_required_components).

```rust
fn build_opt_in(world: & mut World) -> EntityClonerBuilder<OptIn>
```



## bevy_ecs::entity::clone_entities::EntityCloner::build_opt_out

*Function*

Returns a new [`EntityClonerBuilder`] using the given `world` with the [`OptOut`] configuration.

This builder tries to clone every component from the source entity except for components that were
explicitly denied, for example by using the [`deny`](EntityClonerBuilder<OptOut>::deny) method.

Required components are not considered by denied components and must be explicitly denied as well if desired.

```rust
fn build_opt_out(world: & mut World) -> EntityClonerBuilder<OptOut>
```



## bevy_ecs::entity::clone_entities::EntityCloner::clone_entity

*Function*

Clones and inserts components from the `source` entity into `target` entity using the stored configuration.
If this [`EntityCloner`] has [`EntityCloner::linked_cloning`], then it will recursively spawn entities as defined
by [`RelationshipTarget`](crate::relationship::RelationshipTarget) components with
[`RelationshipTarget::LINKED_SPAWN`](crate::relationship::RelationshipTarget::LINKED_SPAWN)

```rust
fn clone_entity(self: & mut Self, world: & mut World, source: Entity, target: Entity)
```



## bevy_ecs::entity::clone_entities::EntityCloner::linked_cloning

*Function*

Returns `true` if this cloner is configured to clone entities referenced in cloned components via [`RelationshipTarget::LINKED_SPAWN`](crate::relationship::RelationshipTarget::LINKED_SPAWN).
This will produce "deep" / recursive clones of relationship trees that have "linked spawn".

```rust
fn linked_cloning(self: &Self) -> bool
```



