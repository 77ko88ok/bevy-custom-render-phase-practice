**bevy_ecs > world > entity_access > world_mut**

# Module: world::entity_access::world_mut

## Contents

**Structs**

- [`EntityWorldMut`](#entityworldmut) - A mutable reference to a particular [`Entity`], and the entire world.

---

## bevy_ecs::world::entity_access::world_mut::EntityWorldMut

*Struct*

A mutable reference to a particular [`Entity`], and the entire world.

This is essentially a performance-optimized `(Entity, &mut World)` tuple,
which caches the [`EntityLocation`] to reduce duplicate lookups.

Since this type provides mutable access to the entire world, only one
[`EntityWorldMut`] can exist at a time for a given world.

See also [`EntityMut`], which allows disjoint mutable access to multiple
entities at once.  Unlike `EntityMut`, this type allows adding and
removing components, and despawning the entity.

# Invariants and Risk

An [`EntityWorldMut`] may point to a despawned entity.
You can check this via [`is_despawned`](Self::is_despawned).
Using an [`EntityWorldMut`] of a despawned entity may panic in some contexts, so read method documentation carefully.

Unless you have strong reason to assume these invariants, you should generally avoid keeping an [`EntityWorldMut`] to an entity that is potentially not spawned.
For example, when inserting a component, that component insert may trigger an observer that despawns the entity.
So, when you don't have full knowledge of what commands may interact with this entity,
do not further use this value without first checking [`is_despawned`](Self::is_despawned).

**Generic Parameters:**
- 'w

**Methods:**

- `fn with_children<impl FnOnce(&mut ChildSpawner)>(self: & mut Self, func: impl Trait) -> & mut Self` - Spawns children of this entity (with a [`ChildOf`] relationship) by taking a function that operates on a [`ChildSpawner`].
- `fn add_children(self: & mut Self, children: &[Entity]) -> & mut Self` - Adds the given children to this entity.
- `fn detach_all_children(self: & mut Self) -> & mut Self` - Removes all the parent-child relationships from this entity.
- `fn insert_children(self: & mut Self, index: usize, children: &[Entity]) -> & mut Self` - Insert children at specific index.
- `fn insert_child(self: & mut Self, index: usize, child: Entity) -> & mut Self` - Insert child at specific index.
- `fn add_child(self: & mut Self, child: Entity) -> & mut Self` - Adds the given child to this entity.
- `fn detach_children(self: & mut Self, children: &[Entity]) -> & mut Self` - Removes the parent-child relationship between this entity and the given entities.
- `fn detach_child(self: & mut Self, child: Entity) -> & mut Self` - Removes the parent-child relationship between this entity and the given entity.
- `fn replace_children(self: & mut Self, children: &[Entity]) -> & mut Self` - Replaces all the related children with a new set of children.
- `fn replace_children_with_difference(self: & mut Self, entities_to_unrelate: &[Entity], entities_to_relate: &[Entity], newly_related_entities: &[Entity]) -> & mut Self` - Replaces all the related children with a new set of children.
- `fn with_child<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Spawns the passed bundle and adds it to this entity as a child.
- `fn into_readonly(self: Self) -> EntityRef<'w>` - Consumes `self` and returns read-only access to all of the entity's
- `fn as_readonly(self: &Self) -> EntityRef` - Gets read-only access to all of the entity's components.
- `fn into_mutable(self: Self) -> EntityMut<'w>` - Consumes `self` and returns non-structural mutable access to all of the
- `fn as_mutable(self: & mut Self) -> EntityMut` - Gets non-structural mutable access to all of the entity's components.
- `fn id(self: &Self) -> Entity` - Returns the [ID](Entity) of the current entity.
- `fn try_location(self: &Self) -> Option<EntityLocation>` - Gets metadata indicating the location where the current entity is stored.
- `fn is_spawned(self: &Self) -> bool` - Returns if the entity is spawned or not.
- `fn try_archetype(self: &Self) -> Option<&Archetype>` - Returns the archetype that the current entity belongs to.
- `fn location(self: &Self) -> EntityLocation` - Gets metadata indicating the location where the current entity is stored.
- `fn archetype(self: &Self) -> &Archetype` - Returns the archetype that the current entity belongs to.
- `fn contains<T>(self: &Self) -> bool` - Returns `true` if the current entity has a component of type `T`.
- `fn contains_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if the current entity has a component identified by `component_id`.
- `fn contains_type_id(self: &Self, type_id: TypeId) -> bool` - Returns `true` if the current entity has a component with the type identified by `type_id`.
- `fn get<T>(self: &Self) -> Option<&T>` - Gets access to the component of type `T` for the current entity.
- `fn components<Q>(self: &Self) -> <Q as >::Item` - Returns read-only components for the current entity that match the query `Q`.
- `fn get_components<Q>(self: &Self) -> Result<<Q as >::Item, QueryAccessError>` - Returns read-only components for the current entity that match the query `Q`,
- `fn get_components_mut_unchecked<Q>(self: & mut Self) -> Result<<Q as >::Item, QueryAccessError>` - Returns components for the current entity that match the query `Q`,
- `fn get_components_mut<Q>(self: & mut Self) -> Result<<Q as >::Item, QueryAccessError>` - Returns components for the current entity that match the query `Q`.
- `fn into_components_mut_unchecked<Q>(self: Self) -> Result<<Q as >::Item, QueryAccessError>` - Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
- `fn into_components_mut<Q>(self: Self) -> Result<<Q as >::Item, QueryAccessError>` - Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
- `fn into_borrow<T>(self: Self) -> Option<&'w T>` - Consumes `self` and gets access to the component of type `T` with
- `fn get_ref<T>(self: &Self) -> Option<Ref<T>>` - Gets access to the component of type `T` for the current entity,
- `fn into_ref<T>(self: Self) -> Option<Ref<'w, T>>` - Consumes `self` and gets access to the component of type `T`
- `fn get_mut<T>(self: & mut Self) -> Option<Mut<T>>` - Gets mutable access to the component of type `T` for the current entity.
- `fn modify_component<T, R, impl FnOnce(&mut T) -> R>(self: & mut Self, f: impl Trait) -> Option<R>` - Temporarily removes a [`Component`] `T` from this [`Entity`] and runs the
- `fn modify_component_by_id<R, impl for<'a> FnOnce(MutUntyped<'a>) -> R>(self: & mut Self, component_id: ComponentId, f: impl Trait) -> Option<R>` - Temporarily removes a [`Component`] `T` from this [`Entity`] and runs the
- `fn get_mut_assume_mutable<T>(self: & mut Self) -> Option<Mut<T>>` - Gets mutable access to the component of type `T` for the current entity.
- `fn into_mut<T>(self: Self) -> Option<Mut<'w, T>>` - Consumes `self` and gets mutable access to the component of type `T`
- `fn into_mut_assume_mutable<T>(self: Self) -> Option<Mut<'w, T>>` - Consumes `self` and gets mutable access to the component of type `T`
- `fn resource<R>(self: &Self) -> &R` - Gets a reference to the resource of the given type
- `fn resource_mut<R>(self: & mut Self) -> Mut<R>` - Gets a mutable reference to the resource of the given type
- `fn get_resource<R>(self: &Self) -> Option<&R>` - Gets a reference to the resource of the given type if it exists
- `fn get_resource_mut<R>(self: & mut Self) -> Option<Mut<R>>` - Gets a mutable reference to the resource of the given type if it exists
- `fn resource_scope<R, U, impl FnOnce(&mut EntityWorldMut, Mut<R>) -> U>(self: & mut Self, f: impl Trait) -> U` - Temporarily removes the requested resource from the [`World`], runs custom user code,
- `fn try_resource_scope<R, U, impl FnOnce(&mut EntityWorldMut, Mut<R>) -> U>(self: & mut Self, f: impl Trait) -> Option<U>` - Temporarily removes the requested resource from the [`World`] if it exists, runs custom user code,
- `fn resource_entities(self: &Self) -> &ResourceEntities` - Retrieves this world's [`ResourceEntities`].
- `fn resource_entity<R>(self: &Self) -> Option<Entity>` - Retrieves the [`Entity`] associated with the resource of type `R`, if it exists.
- `fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>` - Retrieves the change ticks for the given component. This can be useful for implementing change
- `fn get_changed_by<T>(self: &Self) -> Option<MaybeLocation>` - Get the [`MaybeLocation`] from where the given [`Component`] was last changed from.
- `fn get_change_ticks_by_id(self: &Self, component_id: ComponentId) -> Option<ComponentTicks>` - Retrieves the change ticks for the given [`ComponentId`]. This can be useful for implementing change
- `fn get_by_id<F>(self: &Self, component_ids: F) -> Result<<F as >::Ref, EntityComponentError>` - Returns untyped read-only reference(s) to component(s) for the
- `fn into_borrow_by_id<F>(self: Self, component_ids: F) -> Result<<F as >::Ref, EntityComponentError>` - Consumes `self` and returns untyped read-only reference(s) to
- `fn get_mut_by_id<F>(self: & mut Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Returns [untyped mutable reference(s)](MutUntyped) to component(s) for
- `fn get_mut_assume_mutable_by_id<F>(self: & mut Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Returns [untyped mutable reference(s)](MutUntyped) to component(s) for
- `fn into_mut_by_id<F>(self: Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Consumes `self` and returns [untyped mutable reference(s)](MutUntyped)
- `fn into_mut_assume_mutable_by_id<F>(self: Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Consumes `self` and returns [untyped mutable reference(s)](MutUntyped)
- `fn insert<T>(self: & mut Self, bundle: T) -> & mut Self` - Adds a [`Bundle`] of components to the entity.
- `fn insert_with_relationship_hook_mode<T>(self: & mut Self, bundle: T, relationship_hook_mode: RelationshipHookMode) -> & mut Self` - Adds a [`Bundle`] of components to the entity.
- `fn insert_if_new<T>(self: & mut Self, bundle: T) -> & mut Self` - Adds a [`Bundle`] of components to the entity without overwriting.
- `fn insert_by_id(self: & mut Self, component_id: ComponentId, component: OwningPtr) -> & mut Self` - Inserts a dynamic [`Component`] into the entity.
- `fn insert_by_ids<'a, I>(self: & mut Self, component_ids: &[ComponentId], iter_components: I) -> & mut Self` - Inserts a dynamic [`Bundle`] into the entity.
- `fn take<T>(self: & mut Self) -> Option<T>` - Removes all components in the [`Bundle`] from the entity and returns their previous values.
- `fn remove<T>(self: & mut Self) -> & mut Self` - Removes any components in the [`Bundle`] from the entity.
- `fn remove_with_requires<T>(self: & mut Self) -> & mut Self` - Removes all components in the [`Bundle`] and remove all required components for each component in the bundle
- `fn retain<T>(self: & mut Self) -> & mut Self` - Removes any components except those in the [`Bundle`] (and its Required Components) from the entity.
- `fn remove_by_id(self: & mut Self, component_id: ComponentId) -> & mut Self` - Removes a dynamic [`Component`] from the entity if it exists.
- `fn remove_by_ids(self: & mut Self, component_ids: &[ComponentId]) -> & mut Self` - Removes a dynamic bundle from the entity if it exists.
- `fn clear(self: & mut Self) -> & mut Self` - Removes all components associated with the entity.
- `fn despawn_no_free(self: Self) -> Entity` - Despawns the entity without freeing it to the allocator.
- `fn template_context<T, impl FnOnce(&mut TemplateContext) -> crate::error::Result<T>>(self: & mut Self, func: impl Trait) -> crate::error::Result<T>` - Creates a new [`TemplateContext`] for this entity and passes it into the given `func`.
- `fn build_template<T>(self: & mut Self, template: &T) -> crate::error::Result<<T as >::Output>` - Builds the given template using a [`TemplateContext`] generated for this entity.
- `fn despawn(self: Self)` - Despawns the current entity.
- `fn flush(self: Self) -> Entity` - Ensures any commands triggered by the actions of Self are applied, equivalent to [`World::flush`]
- `fn world(self: &Self) -> &World` - Gets read-only access to the world that the current entity belongs to.
- `fn world_mut(self: & mut Self) -> & mut World` - Returns this entity's world.
- `fn into_world_mut(self: Self) -> &'w  mut World` - Returns this entity's [`World`], consuming itself.
- `fn world_scope<U, impl FnOnce(&mut World) -> U>(self: & mut Self, f: impl Trait) -> U` - Gives mutable access to this entity's [`World`] in a temporary scope.
- `fn entity_commands(self: & mut Self) -> EntityCommands` - Creates a new [`EntityCommands`] instance that writes commands
- `fn update_location(self: & mut Self)` - Updates the internal entity location to match the current location in the internal
- `fn is_despawned(self: &Self) -> bool` - Returns if the entity has been despawned.
- `fn entry<'a, T>(self: &'a  mut Self) -> ComponentEntry<'w, 'a, T>` - Gets an Entry into the world for this entity and component for in-place manipulation.
- `fn observe<M, impl IntoEntityObserver<M>>(self: & mut Self, observer: impl Trait) -> & mut Self` - Creates an [`Observer`](crate::observer::Observer) watching for an [`EntityEvent`] of type `E` whose [`EntityEvent::event_target`]
- `fn clone_with_opt_out<impl FnOnce(&mut EntityClonerBuilder<OptOut>) + Send + Sync + 'static>(self: & mut Self, target: Entity, config: impl Trait) -> & mut Self` - Clones parts of an entity (components, observers, etc.) onto another entity,
- `fn clone_with_opt_in<impl FnOnce(&mut EntityClonerBuilder<OptIn>) + Send + Sync + 'static>(self: & mut Self, target: Entity, config: impl Trait) -> & mut Self` - Clones parts of an entity (components, observers, etc.) onto another entity,
- `fn clone_and_spawn(self: & mut Self) -> Entity` - Spawns a clone of this entity and returns the [`Entity`] of the clone.
- `fn clone_and_spawn_with_opt_out<impl FnOnce(&mut EntityClonerBuilder<OptOut>) + Send + Sync + 'static>(self: & mut Self, config: impl Trait) -> Entity` - Spawns a clone of this entity and allows configuring cloning behavior
- `fn clone_and_spawn_with_opt_in<impl FnOnce(&mut EntityClonerBuilder<OptIn>) + Send + Sync + 'static>(self: & mut Self, config: impl Trait) -> Entity` - Spawns a clone of this entity and allows configuring cloning behavior
- `fn clone_components<B>(self: & mut Self, target: Entity) -> & mut Self` - Clones the specified components of this entity and inserts them into another entity.
- `fn move_components<B>(self: & mut Self, target: Entity) -> & mut Self` - Clones the specified components of this entity and inserts them into another entity,
- `fn spawned_by(self: &Self) -> MaybeLocation` - Returns the source code location from which this entity has last been spawned.
- `fn spawn_tick(self: &Self) -> Tick` - Returns the [`Tick`] at which this entity has last been spawned.
- `fn reborrow_scope<U, impl FnOnce(EntityWorldMut) -> U>(self: & mut Self, f: impl Trait) -> U` - Reborrows this entity in a temporary scope.
- `fn trigger<'t, E, impl FnOnce(Entity) -> E>(self: & mut Self, event_fn: impl Trait) -> & mut Self` - Passes the current entity into the given function, and triggers the [`EntityEvent`] returned by that function.
- `fn insert_reflect(self: & mut Self, component: Box<dyn PartialReflect>) -> & mut Self` - Adds the given boxed reflect component or bundle to the entity using the reflection data in
- `fn insert_reflect_with_registry<T>(self: & mut Self, component: Box<dyn PartialReflect>) -> & mut Self` - Same as [`insert_reflect`](EntityWorldMut::insert_reflect), but using
- `fn remove_reflect(self: & mut Self, component_type_path: Cow<'static, str>) -> & mut Self` - Removes from the entity the component or bundle with the given type path registered in [`AppTypeRegistry`].
- `fn remove_reflect_with_registry<T>(self: & mut Self, component_type_path: Cow<'static, str>) -> & mut Self` - Same as [`remove_reflect`](EntityWorldMut::remove_reflect), but using
- `fn take_reflect(self: & mut Self, component_type_path: Cow<'static, str>) -> Option<Box<dyn Reflect>>` - Takes from the entity the component or bundle with the given type path registered in [`AppTypeRegistry`].
- `fn take_reflect_with_registry<T>(self: & mut Self, component_type_path: Cow<'static, str>) -> Option<Box<dyn Reflect>>` - Same as [`take_reflect`](EntityWorldMut::take_reflect), but using
- `fn with_related<R, impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Spawns an entity related to this entity (with the `R` relationship) by taking a bundle
- `fn with_related_entities<R, impl FnOnce(&mut RelatedSpawner<R>)>(self: & mut Self, func: impl Trait) -> & mut Self` - Spawns entities related to this entity (with the `R` relationship) by taking a function that operates on a [`RelatedSpawner`].
- `fn add_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self` - Relates the given entities to this entity with the relation `R`.
- `fn detach_all_related<R>(self: & mut Self) -> & mut Self` - Removes the relation `R` between this entity and all its related entities.
- `fn insert_related<R>(self: & mut Self, index: usize, related: &[Entity]) -> & mut Self` - Relates the given entities to this entity with the relation `R`, starting at this particular index.
- `fn remove_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self` - Removes the relation `R` between this entity and the given entities.
- `fn replace_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self` - Replaces all the related entities with a new set of entities.
- `fn replace_related_with_difference<R>(self: & mut Self, entities_to_unrelate: &[Entity], entities_to_relate: &[Entity], newly_related_entities: &[Entity]) -> & mut Self` - Replaces all the related entities with a new set of entities.
- `fn add_one_related<R>(self: & mut Self, entity: Entity) -> & mut Self` - Relates the given entity to this with the relation `R`.
- `fn despawn_related<S>(self: & mut Self) -> & mut Self` - Despawns entities that relate to this one via the given [`RelationshipTarget`].
- `fn despawn_children(self: & mut Self) -> & mut Self` - Despawns the children of this entity.
- `fn insert_recursive<S, impl Bundle + Clone>(self: & mut Self, bundle: impl Trait) -> & mut Self` - Inserts a component or bundle of components into the entity and all related entities,
- `fn remove_recursive<S, B>(self: & mut Self) -> & mut Self` - Removes a component or bundle of components of type `B` from the entity and all related entities,



