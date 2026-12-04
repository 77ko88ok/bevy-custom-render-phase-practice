**bevy_ecs > reflect > from_world**

# Module: reflect::from_world

## Contents

**Structs**

- [`ReflectFromWorld`](#reflectfromworld) - A struct used to operate on the reflected [`FromWorld`] trait of a type.
- [`ReflectFromWorldFns`](#reflectfromworldfns) - The raw function pointers needed to make up a [`ReflectFromWorld`].

---

## bevy_ecs::reflect::from_world::ReflectFromWorld

*Struct*

A struct used to operate on the reflected [`FromWorld`] trait of a type.

A [`ReflectFromWorld`] for type `T` can be obtained via
[`bevy_reflect::TypeRegistration::data`].

**Tuple Struct**: `()`

**Methods:**

- `fn from_world(self: &Self, world: & mut World) -> Box<dyn Reflect>` - Constructs default reflected [`FromWorld`] from world using [`from_world()`](FromWorld::from_world).
- `fn new(fns: ReflectFromWorldFns) -> Self` - Create a custom implementation of [`ReflectFromWorld`].
- `fn fn_pointers(self: &Self) -> &ReflectFromWorldFns` - The underlying function pointers implementing methods on `ReflectFromWorld`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_ecs::reflect::from_world::ReflectFromWorldFns

*Struct*

The raw function pointers needed to make up a [`ReflectFromWorld`].

**Fields:**
- `from_world: fn(...)` - Function pointer implementing [`ReflectFromWorld::from_world()`].

**Methods:**

- `fn new<T>() -> Self` - Get the default set of [`ReflectFromWorldFns`] for a specific type using its

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



