**bevy_ecs > entity > clone_entities**

# Module: entity::clone_entities

## Contents

**Structs**

- [`ComponentCloneCtx`](#componentclonectx) - Context for component clone handlers.
- [`EntityCloner`](#entitycloner) -  A configuration determining how to clone entities. This can be built using [`EntityCloner::build_opt_out`]/
- [`EntityClonerBuilder`](#entityclonerbuilder) - A builder for configuring [`EntityCloner`]. See [`EntityCloner`] for more information.
- [`OptIn`](#optin) - Generic for [`EntityClonerBuilder`] that makes the cloner try to clone every component that was explicitly
- [`OptOut`](#optout) - Generic for [`EntityClonerBuilder`] that makes the cloner try to clone every component from the source entity
- [`SourceComponent`](#sourcecomponent) - Provides read access to the source component (the component being cloned) in a [`ComponentCloneFn`].

---

## bevy_ecs::entity::clone_entities::ComponentCloneCtx

*Struct*

Context for component clone handlers.

Provides fast access to useful resources like [`AppTypeRegistry`](crate::reflect::AppTypeRegistry)
and allows component clone handler to get information about component being cloned.

**Generic Parameters:**
- 'a
- 'b

**Methods:**

- `fn target_component_written(self: &Self) -> bool` - Returns true if [`write_target_component`](`Self::write_target_component`) was called before.
- `fn moving(self: &Self) -> bool` - Returns `true` if used in moving context
- `fn source(self: &Self) -> Entity` - Returns the current source entity.
- `fn target(self: &Self) -> Entity` - Returns the current target entity.
- `fn component_id(self: &Self) -> ComponentId` - Returns the [`ComponentId`] of the component being cloned.
- `fn component_info(self: &Self) -> &ComponentInfo` - Returns the [`ComponentInfo`] of the component being cloned.
- `fn linked_cloning(self: &Self) -> bool` - Returns true if the [`EntityCloner`] is configured to recursively clone entities. When this is enabled,
- `fn entity_mapper(self: & mut Self) -> & mut dyn EntityMapper` - Returns this context's [`EntityMapper`].
- `fn write_target_component<C>(self: & mut Self, component: C)` - Writes component data to target entity.
- `fn write_target_component_ptr(self: & mut Self, ptr: Ptr)` - Writes component data to target entity by providing a pointer to source component data.
- `fn write_target_component_reflect(self: & mut Self, component: Box<dyn bevy_reflect::Reflect>)` - Writes component data to target entity.
- `fn type_registry(self: &Self) -> Option<&crate::reflect::AppTypeRegistry>` - Returns [`AppTypeRegistry`](`crate::reflect::AppTypeRegistry`) if it exists in the world.
- `fn queue_entity_clone(self: & mut Self, entity: Entity)` - Queues the `entity` to be cloned by the current [`EntityCloner`]
- `fn queue_deferred<impl FnOnce(&mut World, &mut dyn EntityMapper) + 'static>(self: & mut Self, deferred: impl Trait)` - Queues a deferred clone operation, which will run with exclusive [`World`] access immediately after calling the clone handler for each component on an entity.



## bevy_ecs::entity::clone_entities::EntityCloner

*Struct*

 A configuration determining how to clone entities. This can be built using [`EntityCloner::build_opt_out`]/
 [`opt_in`](EntityCloner::build_opt_in), which
 returns an [`EntityClonerBuilder`].

 After configuration is complete an entity can be cloned using [`Self::clone_entity`].

```
 use bevy_ecs::prelude::*;
 use bevy_ecs::entity::EntityCloner;

 #[derive(Component, Clone, PartialEq, Eq)]
 struct A {
     field: usize,
 }

 let mut world = World::default();

 let component = A { field: 5 };

 let entity = world.spawn(component.clone()).id();
 let entity_clone = world.spawn_empty().id();

 EntityCloner::build_opt_out(&mut world).clone_entity(entity, entity_clone);

 assert!(world.get::<A>(entity_clone).is_some_and(|c| *c == component));
```

 # Default cloning strategy
 By default, all types that derive [`Component`] and implement either [`Clone`] or `Reflect` (with `ReflectComponent`) will be cloned
 (with `Clone`-based implementation preferred in case component implements both).

 It should be noted that if `Component` is implemented manually or if `Clone` implementation is conditional
 (like when deriving `Clone` for a type with a generic parameter without `Clone` bound),
 the component will be cloned using the [default cloning strategy](crate::component::ComponentCloneBehavior::global_default_fn).
 To use `Clone`-based handler ([`ComponentCloneBehavior::clone`]) in this case it should be set manually using one
 of the methods mentioned in the [Clone Behaviors](#Clone-Behaviors) section

 Here's an example of how to do it using [`clone_behavior`](Component::clone_behavior):
 ```
 # use bevy_ecs::prelude::*;
 # use bevy_ecs::component::{StorageType, ComponentCloneBehavior, Mutable};
 #[derive(Clone, Component)]
 #[component(clone_behavior = clone::<Self>())]
 struct SomeComponent;

 ```

 # Clone Behaviors
 [`EntityCloner`] clones entities by cloning components using [`ComponentCloneBehavior`], and there are multiple layers
 to decide which handler to use for which component. The overall hierarchy looks like this (priority from most to least):
 1. local overrides using [`EntityClonerBuilder::override_clone_behavior`]
 2. component-defined handler using [`Component::clone_behavior`]
 3. default handler override using [`EntityClonerBuilder::with_default_clone_fn`].
 4. reflect-based or noop default clone handler depending on if `bevy_reflect` feature is enabled or not.

 # Moving components
 [`EntityCloner`] can be configured to move components instead of cloning them by using [`EntityClonerBuilder::move_components`].
 In this mode components will be moved - removed from source entity and added to the target entity.

 Components with [`ComponentCloneBehavior::Ignore`] clone behavior will not be moved, while components that
 have a [`ComponentCloneBehavior::Custom`] clone behavior will be cloned using it and then removed from the source entity.
 All other components will be bitwise copied from the source entity onto the target entity and then removed without dropping.

 Choosing to move components instead of cloning makes [`EntityClonerBuilder::with_default_clone_fn`] ineffective since it's replaced by
 move handler for components that have [`ComponentCloneBehavior::Default`] clone behavior.

 Note that moving components still triggers `on_remove` hooks/observers on source entity and `on_insert`/`on_add` hooks/observers on the target entity.

**Methods:**

- `fn build_opt_out(world: & mut World) -> EntityClonerBuilder<OptOut>` - Returns a new [`EntityClonerBuilder`] using the given `world` with the [`OptOut`] configuration.
- `fn build_opt_in(world: & mut World) -> EntityClonerBuilder<OptIn>` - Returns a new [`EntityClonerBuilder`] using the given `world` with the [`OptIn`] configuration.
- `fn linked_cloning(self: &Self) -> bool` - Returns `true` if this cloner is configured to clone entities referenced in cloned components via [`RelationshipTarget::LINKED_SPAWN`](crate::relationship::RelationshipTarget::LINKED_SPAWN).
- `fn clone_entity(self: & mut Self, world: & mut World, source: Entity, target: Entity)` - Clones and inserts components from the `source` entity into `target` entity using the stored configuration.
- `fn spawn_clone(self: & mut Self, world: & mut World, source: Entity) -> Entity` - Clones and inserts components from the `source` entity into a newly spawned entity using the stored configuration.
- `fn clone_entity_mapped(self: & mut Self, world: & mut World, source: Entity, mapper: & mut dyn EntityMapper) -> Entity` - Clones the entity into whatever entity `mapper` chooses for it.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::entity::clone_entities::EntityClonerBuilder

*Struct*

A builder for configuring [`EntityCloner`]. See [`EntityCloner`] for more information.

**Generic Parameters:**
- 'w
- Filter

**Methods:**

- `fn clone_entity(self: & mut Self, source: Entity, target: Entity) -> & mut Self` - Internally calls [`EntityCloner::clone_entity`] on the builder's [`World`].
- `fn finish(self: Self) -> EntityCloner` - Finishes configuring [`EntityCloner`] returns it.
- `fn with_default_clone_fn(self: & mut Self, clone_fn: ComponentCloneFn) -> & mut Self` - Sets the default clone function to use.
- `fn move_components(self: & mut Self, enable: bool) -> & mut Self` - Sets whether the cloner should remove any components that were cloned,
- `fn override_clone_behavior<T>(self: & mut Self, clone_behavior: ComponentCloneBehavior) -> & mut Self` - Overrides the [`ComponentCloneBehavior`] for a component in this builder.
- `fn override_clone_behavior_with_id(self: & mut Self, component_id: ComponentId, clone_behavior: ComponentCloneBehavior) -> & mut Self` - Overrides the [`ComponentCloneBehavior`] for a component with the given `component_id` in this builder.
- `fn remove_clone_behavior_override<T>(self: & mut Self) -> & mut Self` - Removes a previously set override of [`ComponentCloneBehavior`] for a component in this builder.
- `fn remove_clone_behavior_override_with_id(self: & mut Self, component_id: ComponentId) -> & mut Self` - Removes a previously set override of [`ComponentCloneBehavior`] for a given `component_id` in this builder.
- `fn linked_cloning(self: & mut Self, linked_cloning: bool) -> & mut Self` - When true this cloner will be configured to clone entities referenced in cloned components via [`RelationshipTarget::LINKED_SPAWN`](crate::relationship::RelationshipTarget::LINKED_SPAWN).
- `fn without_required_components<impl FnOnce(&mut Self)>(self: & mut Self, builder: impl Trait) -> & mut Self` - By default, any components allowed through the filter will automatically
- `fn allow<T>(self: & mut Self) -> & mut Self` - Adds all components of the bundle to the list of components to clone.
- `fn allow_if_new<T>(self: & mut Self) -> & mut Self` - Adds all components of the bundle to the list of components to clone if
- `fn allow_by_ids<M, impl FilterableIds<M>>(self: & mut Self, ids: impl Trait) -> & mut Self` - Extends the list of components to clone.
- `fn allow_by_ids_if_new<M, impl FilterableIds<M>>(self: & mut Self, ids: impl Trait) -> & mut Self` - Extends the list of components to clone if the target does not contain them.
- `fn without_required_by_components<impl FnOnce(&mut Self)>(self: & mut Self, builder: impl Trait) -> & mut Self` - By default, any components denied through the filter will automatically
- `fn insert_mode(self: & mut Self, insert_mode: InsertMode) -> & mut Self` - Sets whether components are always cloned ([`InsertMode::Replace`], the default) or only if it is missing
- `fn deny<T>(self: & mut Self) -> & mut Self` - Disallows all components of the bundle from being cloned.
- `fn deny_by_ids<M, impl FilterableIds<M>>(self: & mut Self, ids: impl Trait) -> & mut Self` - Extends the list of components that shouldn't be cloned.
- `fn add_observers(self: & mut Self, add_observers: bool) -> & mut Self` - Sets the option to automatically add cloned entities to the observers targeting source entity.



## bevy_ecs::entity::clone_entities::OptIn

*Struct*

Generic for [`EntityClonerBuilder`] that makes the cloner try to clone every component that was explicitly
allowed from the source entity, for example by using the [`allow`](EntityClonerBuilder::allow) method.

Required components are also cloned when the target entity does not contain them.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::entity::clone_entities::OptOut

*Struct*

Generic for [`EntityClonerBuilder`] that makes the cloner try to clone every component from the source entity
except for components that were explicitly denied, for example by using the
[`deny`](EntityClonerBuilder::deny) method.

Required components are not considered by denied components and must be explicitly denied as well if desired.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::entity::clone_entities::SourceComponent

*Struct*

Provides read access to the source component (the component being cloned) in a [`ComponentCloneFn`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn read<C>(self: &Self) -> Option<&C>` - Returns a reference to the component on the source entity.
- `fn ptr(self: &Self) -> Ptr<'a>` - Returns the "raw" pointer to the source component.
- `fn id(self: &Self) -> ComponentId` - Returns the [`ComponentId`] of the source component.
- `fn read_reflect(self: &Self, registry: &bevy_reflect::TypeRegistry) -> Option<&dyn bevy_reflect::Reflect>` - Returns a reference to the component on the source entity as [`&dyn Reflect`](bevy_reflect::Reflect).



