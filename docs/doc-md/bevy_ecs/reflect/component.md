**bevy_ecs > reflect > component**

# Module: reflect::component

## Contents

**Structs**

- [`ReflectComponent`](#reflectcomponent) - A struct used to operate on reflected [`Component`] trait of a type.
- [`ReflectComponentFns`](#reflectcomponentfns) - The raw function pointers needed to make up a [`ReflectComponent`].

---

## bevy_ecs::reflect::component::ReflectComponent

*Struct*

A struct used to operate on reflected [`Component`] trait of a type.

A [`ReflectComponent`] for type `T` can be obtained via
[`bevy_reflect::TypeRegistration::data`].

**Tuple Struct**: `()`

**Methods:**

- `fn insert(self: &Self, entity: & mut EntityWorldMut, component: &dyn PartialReflect, registry: &TypeRegistry)` - Insert a reflected [`Component`] into the entity like [`insert()`](EntityWorldMut::insert).
- `fn apply<'a, impl Into<EntityMut<'a>>>(self: &Self, entity: impl Trait, component: &dyn PartialReflect)` - Uses reflection to set the value of this [`Component`] type in the entity to the given value.
- `fn apply_or_insert_mapped(self: &Self, entity: & mut EntityWorldMut, component: &dyn PartialReflect, registry: &TypeRegistry, map: & mut dyn EntityMapper, relationship_hook_mode: RelationshipHookMode)` - Uses reflection to set the value of this [`Component`] type in the entity to the given value or insert a new one if it does not exist.
- `fn remove(self: &Self, entity: & mut EntityWorldMut)` - Removes this [`Component`] type from the entity. Does nothing if it doesn't exist.
- `fn take(self: &Self, entity: & mut EntityWorldMut) -> Option<Box<dyn Reflect>>` - Removes this [`Component`] from the entity and returns its previous value.
- `fn contains<'w, 's, impl Into<FilteredEntityRef<'w, 's>>>(self: &Self, entity: impl Trait) -> bool` - Returns whether entity contains this [`Component`]
- `fn reflect<'w, 's, impl Into<FilteredEntityRef<'w, 's>>>(self: &Self, entity: impl Trait) -> Option<&'w dyn Reflect>` - Gets the value of this [`Component`] type from the entity as a reflected reference.
- `fn reflect_mut<'w, 's, impl Into<FilteredEntityMut<'w, 's>>>(self: &Self, entity: impl Trait) -> Option<Mut<'w, dyn Reflect>>` - Gets the value of this [`Component`] type from the entity as a mutable reflected reference.
- `fn reflect_unchecked_mut<'a>(self: &Self, entity: UnsafeEntityCell<'a>) -> Option<Mut<'a, dyn Reflect>>` - # Safety
- `fn copy(self: &Self, source_world: &World, destination_world: & mut World, source_entity: Entity, destination_entity: Entity, registry: &TypeRegistry)` - Gets the value of this [`Component`] type from entity from `source_world` and [applies](Self::apply()) it to the value of this [`Component`] type in entity in `destination_world`.
- `fn register_component(self: &Self, world: & mut World) -> ComponentId` - Register the type of this [`Component`] in [`World`], returning its [`ComponentId`].
- `fn new(fns: ReflectComponentFns) -> Self` - Create a custom implementation of [`ReflectComponent`].
- `fn fn_pointers(self: &Self) -> &ReflectComponentFns` - The underlying function pointers implementing methods on `ReflectComponent`.
- `fn map_entities(self: &Self, component: & mut dyn Reflect, func: & mut dyn EntityMapper)` - Calls a dynamic version of [`Component::map_entities`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_ecs::reflect::component::ReflectComponentFns

*Struct*

The raw function pointers needed to make up a [`ReflectComponent`].

This is used when creating custom implementations of [`ReflectComponent`] with
[`ReflectComponent::new()`].

> **Note:**
> Creating custom implementations of [`ReflectComponent`] is an advanced feature that most users
> will not need.
> Usually a [`ReflectComponent`] is created for a type by deriving [`Reflect`]
> and adding the `#[reflect(Component)]` attribute.
> After adding the component to the [`TypeRegistry`],
> its [`ReflectComponent`] can then be retrieved when needed.

Creating a custom [`ReflectComponent`] may be useful if you need to create new component types
at runtime, for example, for scripting implementations.

By creating a custom [`ReflectComponent`] and inserting it into a type's
[`TypeRegistration`][bevy_reflect::TypeRegistration],
you can modify the way that reflected components of that type will be inserted into the Bevy
world.

**Fields:**
- `insert: fn(...)` - Function pointer implementing [`ReflectComponent::insert()`].
- `apply: fn(...)` - Function pointer implementing [`ReflectComponent::apply()`].
- `apply_or_insert_mapped: fn(...)` - Function pointer implementing [`ReflectComponent::apply_or_insert_mapped()`].
- `remove: fn(...)` - Function pointer implementing [`ReflectComponent::remove()`].
- `take: fn(...)` - Function pointer implementing [`ReflectComponent::take()`].
- `contains: fn(...)` - Function pointer implementing [`ReflectComponent::contains()`].
- `reflect: fn(...)` - Function pointer implementing [`ReflectComponent::reflect()`].
- `reflect_mut: fn(...)` - Function pointer implementing [`ReflectComponent::reflect_mut()`].
- `map_entities: fn(...)` - Function pointer implementing [`ReflectComponent::map_entities()`].
- `reflect_unchecked_mut: fn(...)` - Function pointer implementing [`ReflectComponent::reflect_unchecked_mut()`].
- `copy: fn(...)` - Function pointer implementing [`ReflectComponent::copy()`].
- `register_component: fn(...)` - Function pointer implementing [`ReflectComponent::register_component()`].

**Methods:**

- `fn new<T>() -> Self` - Get the default set of [`ReflectComponentFns`] for a specific component type using its

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



