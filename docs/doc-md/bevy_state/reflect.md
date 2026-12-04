**bevy_state > reflect**

# Module: reflect

## Contents

**Structs**

- [`ReflectFreelyMutableState`](#reflectfreelymutablestate) - A struct used to operate on the reflected [`FreelyMutableState`] trait of a type.
- [`ReflectFreelyMutableStateFns`](#reflectfreelymutablestatefns) - The raw function pointers needed to make up a [`ReflectFreelyMutableState`].
- [`ReflectState`](#reflectstate) - A struct used to operate on the reflected [`States`] trait of a type.
- [`ReflectStateFns`](#reflectstatefns) - The raw function pointers needed to make up a [`ReflectState`].

---

## bevy_state::reflect::ReflectFreelyMutableState

*Struct*

A struct used to operate on the reflected [`FreelyMutableState`] trait of a type.

A [`ReflectFreelyMutableState`] for type `T` can be obtained via
[`bevy_reflect::TypeRegistration::data`].

**Tuple Struct**: `()`

**Methods:**

- `fn set_next_state(self: &Self, world: & mut World, state: &dyn Reflect, registry: &TypeRegistry)` - Tentatively set a pending state transition to a reflected [`ReflectFreelyMutableState`].
- `fn set_next_state_if_different(self: &Self, world: & mut World, state: &dyn Reflect, registry: &TypeRegistry)` - Tentatively set a pending state transition to a reflected [`ReflectFreelyMutableState`], skipping state transitions if the target state is the same as the current state.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_state::reflect::ReflectFreelyMutableStateFns

*Struct*

The raw function pointers needed to make up a [`ReflectFreelyMutableState`].

**Fields:**
- `set_next_state: fn(...)` - Function pointer implementing [`ReflectFreelyMutableState::set_next_state()`].
- `set_next_state_if_different: fn(...)` - Function pointer implementing [`ReflectFreelyMutableState::set_next_state_if_different()`].

**Methods:**

- `fn new<T>() -> Self` - Get the default set of [`ReflectFreelyMutableStateFns`] for a specific component type using its

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_state::reflect::ReflectState

*Struct*

A struct used to operate on the reflected [`States`] trait of a type.

A [`ReflectState`] for type `T` can be obtained via
[`bevy_reflect::TypeRegistration::data`].

**Tuple Struct**: `()`

**Methods:**

- `fn reflect<'a>(self: &Self, world: &'a World) -> Option<&'a dyn Reflect>` - Gets the value of this [`States`] type from the world as a reflected reference.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_state::reflect::ReflectStateFns

*Struct*

The raw function pointers needed to make up a [`ReflectState`].

**Fields:**
- `reflect: fn(...)` - Function pointer implementing [`ReflectState::reflect()`].

**Methods:**

- `fn new<T>() -> Self` - Get the default set of [`ReflectStateFns`] for a specific component type using its

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



