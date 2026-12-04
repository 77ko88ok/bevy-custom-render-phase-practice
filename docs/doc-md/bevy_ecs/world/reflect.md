**bevy_ecs > world > reflect**

# Module: world::reflect

## Contents

**Enums**

- [`GetComponentReflectError`](#getcomponentreflecterror) - The error type returned by [`World::get_reflect`] and [`World::get_reflect_mut`].

---

## bevy_ecs::world::reflect::GetComponentReflectError

*Enum*

The error type returned by [`World::get_reflect`] and [`World::get_reflect_mut`].

**Variants:**
- `NoCorrespondingComponentId(core::any::TypeId)` - There is no [`ComponentId`] corresponding to the given [`TypeId`].
- `EntityDoesNotHaveComponent{ entity: crate::Entity, type_id: core::any::TypeId, component_id: crate::ComponentId, component_name: Option<bevy_utils::prelude::DebugName> }` - The given [`Entity`] does not have a [`Component`] corresponding to the given [`TypeId`].
- `MissingAppTypeRegistry` - The [`World`] was missing the [`AppTypeRegistry`] resource.
- `MissingReflectFromPtrTypeData(core::any::TypeId)` - The [`World`]'s [`TypeRegistry`] did not contain [`TypeData`] for [`ReflectFromPtr`] for the given [`TypeId`].

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



