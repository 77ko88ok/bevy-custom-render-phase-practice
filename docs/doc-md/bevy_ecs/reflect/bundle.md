**bevy_ecs > reflect > bundle**

# Module: reflect::bundle

## Contents

**Structs**

- [`ReflectBundle`](#reflectbundle) - A struct used to operate on reflected [`Bundle`] trait of a type.
- [`ReflectBundleFns`](#reflectbundlefns) - The raw function pointers needed to make up a [`ReflectBundle`].

---

## bevy_ecs::reflect::bundle::ReflectBundle

*Struct*

A struct used to operate on reflected [`Bundle`] trait of a type.

A [`ReflectBundle`] for type `T` can be obtained via
[`bevy_reflect::TypeRegistration::data`].

**Tuple Struct**: `()`

**Methods:**

- `fn insert(self: &Self, entity: & mut EntityWorldMut, bundle: &dyn PartialReflect, registry: &TypeRegistry)` - Insert a reflected [`Bundle`] into the entity like [`insert()`](EntityWorldMut::insert).
- `fn apply<'a, impl Into<EntityMut<'a>>>(self: &Self, entity: impl Trait, bundle: &dyn PartialReflect, registry: &TypeRegistry)` - Uses reflection to set the value of this [`Bundle`] type in the entity to the given value.
- `fn apply_or_insert_mapped(self: &Self, entity: & mut EntityWorldMut, bundle: &dyn PartialReflect, registry: &TypeRegistry, mapper: & mut dyn EntityMapper, relationship_hook_mode: RelationshipHookMode)` - Uses reflection to set the value of this [`Bundle`] type in the entity to the given value or insert a new one if it does not exist.
- `fn remove(self: &Self, entity: & mut EntityWorldMut) -> &ReflectBundle` - Removes this [`Bundle`] type from the entity. Does nothing if it doesn't exist.
- `fn take(self: &Self, entity: & mut EntityWorldMut) -> Option<Box<dyn Reflect>>` - Removes all components in the [`Bundle`] from the entity and returns their previous values.
- `fn new(fns: ReflectBundleFns) -> Self` - Create a custom implementation of [`ReflectBundle`].
- `fn fn_pointers(self: &Self) -> &ReflectBundleFns` - The underlying function pointers implementing methods on `ReflectBundle`.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::reflect::bundle::ReflectBundleFns

*Struct*

The raw function pointers needed to make up a [`ReflectBundle`].

The also [`ReflectComponentFns`](`super::component::ReflectComponentFns`).

**Fields:**
- `insert: fn(...)` - Function pointer implementing [`ReflectBundle::insert`].
- `apply: fn(...)` - Function pointer implementing [`ReflectBundle::apply`].
- `apply_or_insert_mapped: fn(...)` - Function pointer implementing [`ReflectBundle::apply_or_insert_mapped`].
- `remove: fn(...)` - Function pointer implementing [`ReflectBundle::remove`].
- `take: fn(...)` - Function pointer implementing [`ReflectBundle::take`].

**Methods:**

- `fn new<T>() -> Self` - Get the default set of [`ReflectBundleFns`] for a specific bundle type using its

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



