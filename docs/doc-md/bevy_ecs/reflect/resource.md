**bevy_ecs > reflect > resource**

# Module: reflect::resource

## Contents

**Structs**

- [`ReflectResource`](#reflectresource) - A struct that marks a reflected [`Resource`] of a type.

---

## bevy_ecs::reflect::resource::ReflectResource

*Struct*

A struct that marks a reflected [`Resource`] of a type.

This is struct does not provide any functionality.
It implies the existence of a reflected [`Component`](crate::component::Component) of the same type,
which is meant to be used instead.

```rust,ignore
#[derive(Resource, Reflect)]
#[reflect(Resource)]
struct ResA;

// is the same as:

#[derive(Resource, Component, Reflect)]
#[reflect(Resource, Component)]
struct ResA;
```

A [`ReflectResource`] for type `T` can be obtained via
[`bevy_reflect::TypeRegistration::data`].

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
  - `fn insert_dependencies(type_registration: & mut TypeRegistration)`



