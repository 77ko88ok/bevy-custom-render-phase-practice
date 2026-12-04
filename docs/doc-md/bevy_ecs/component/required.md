**bevy_ecs > component > required**

# Module: component::required

## Contents

**Structs**

- [`RequiredComponent`](#requiredcomponent) - Metadata associated with a required component. See [`Component`] for details.
- [`RequiredComponentConstructor`](#requiredcomponentconstructor) - A Required Component constructor. See [`Component`] for details.
- [`RequiredComponents`](#requiredcomponents) - The collection of metadata for components that are required for a given component.
- [`RequiredComponentsRegistrator`](#requiredcomponentsregistrator) - This is a safe handle around `ComponentsRegistrator` and `RequiredComponents` to register required components.

**Enums**

- [`RequiredComponentsError`](#requiredcomponentserror) - An error returned when the registration of a required component fails.

---

## bevy_ecs::component::required::RequiredComponent

*Struct*

Metadata associated with a required component. See [`Component`] for details.

**Fields:**
- `constructor: RequiredComponentConstructor` - The constructor used for the required component.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::component::required::RequiredComponentConstructor

*Struct*

A Required Component constructor. See [`Component`] for details.

**Tuple Struct**: `()`

**Methods:**

- `fn new<C, impl Fn() -> C + 'static>(component_id: ComponentId, constructor: impl Trait) -> Self` - Creates a new instance of `RequiredComponentConstructor` for the given type

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::component::required::RequiredComponents

*Struct*

The collection of metadata for components that are required for a given component.

For more information, see the "Required Components" section of [`Component`].

**Methods:**

- `fn iter_ids(self: &Self) -> impl Trait` - Iterates the ids of all required components. This includes recursive required components.
- `fn iter_direct_ids(self: &Self) -> impl Trait` - Iterates the ids of all required components. This is only directly required components.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::component::required::RequiredComponentsError

*Enum*

An error returned when the registration of a required component fails.

**Variants:**
- `DuplicateRegistration(crate::ComponentId, crate::ComponentId)` - The component is already a directly required component for the requiree.
- `CyclicRequirement(crate::ComponentId, crate::ComponentId)` - Adding the given requirement would create a cycle.
- `ArchetypeExists(crate::ComponentId)` - An archetype with the component that requires other components already exists

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_ecs::component::required::RequiredComponentsRegistrator

*Struct*

This is a safe handle around `ComponentsRegistrator` and `RequiredComponents` to register required components.

**Generic Parameters:**
- 'a
- 'w

**Methods:**

- `fn components_registrator(self: & mut Self) -> & mut ComponentsRegistrator<'w>` - Provides access to the current [`World`](crate::world::World)'s [`ComponentsRegistrator`]
- `fn register_required<C, impl Fn() -> C + 'static>(self: & mut Self, constructor: impl Trait)` - Registers the [`Component`] `C` as an explicitly required component.
- `fn register_required_by_id<C, impl Fn() -> C + 'static>(self: & mut Self, component_id: ComponentId, constructor: impl Trait)` - Registers the [`Component`] with the given `component_id` ID as an explicitly required component.
- `fn register_required_dynamic_with<impl FnOnce() -> RequiredComponentConstructor>(self: & mut Self, component_id: ComponentId, constructor: impl Trait)` - Registers the [`Component`] with the given `component_id` ID as an explicitly required component.



