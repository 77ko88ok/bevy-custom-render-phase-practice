**bevy_ecs > reflect**

# Module: reflect

## Contents

**Structs**

- [`AppTypeRegistry`](#apptyperegistry) - A [`Resource`] storing [`TypeRegistry`] for

**Functions**

- [`from_reflect_with_fallback`](#from_reflect_with_fallback) - Creates a `T` from a `&dyn PartialReflect`.

---

## bevy_ecs::reflect::AppTypeRegistry

*Struct*

A [`Resource`] storing [`TypeRegistry`] for
type registrations relevant to a whole app.

**Tuple Struct**: `(bevy_reflect::TypeRegistryArc)`

**Methods:**

- `fn new_with_derived_types() -> Self` - Creates [`AppTypeRegistry`] and automatically registers all types deriving [`Reflect`].

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::reflect::from_reflect_with_fallback

*Function*

Creates a `T` from a `&dyn PartialReflect`.

This will try the following strategies, in this order:

- use the reflected `FromReflect`, if it's present and doesn't fail;
- use the reflected `Default`, if it's present, and then call `apply` on the result;
- use the reflected `FromWorld`, just like the `Default`.

The first one that is present and doesn't fail will be used.

# Panics

If any strategy produces a `Box<dyn Reflect>` that doesn't store a value of type `T`
this method will panic.

If none of the strategies succeed, this method will panic.

```rust
fn from_reflect_with_fallback<T>(reflected: &dyn PartialReflect, world: & mut crate::world::World, registry: &bevy_reflect::TypeRegistry) -> T
```



