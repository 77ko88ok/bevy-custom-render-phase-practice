**bevy_camera**

# Module: bevy_camera

## Contents

**Modules**

- [`prelude`](#prelude) - The camera prelude.
- [`primitives`](#primitives)
- [`visibility`](#visibility) - Components that control the visibility of entities.

**Structs**

- [`CameraPlugin`](#cameraplugin)
- [`CameraUpdateSystems`](#cameraupdatesystems) - Label for `camera_system<T>`, shared across all `T`.

---

## bevy_camera::CameraPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_camera::CameraUpdateSystems

*Struct*

Label for `camera_system<T>`, shared across all `T`.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## Module: prelude

The camera prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: primitives



## Module: visibility

Components that control the visibility of entities.

## What is the difference between visibility components

There are three components that indicate various kinds
of visibility modes of an entity:
- [`Visibility`]
- [`InheritedVisibility`]
- [`ViewVisibility`]

[`Visibility`] is the user-defined visibility.
It is the only component that users should typically add to an entity[^1],
the other two are then added automatically.

[`InheritedVisibility`] is computed by propagation through the entity hierarchy.
Entities with [`Visibility::Inherited`] copy the visibility
of their parent entities. If they have no [`ChildOf`] component, they are visible.
The propagation is done in `visibility_propagate_system`, which runs
in the [`PostUpdate`] schedule.

[`ViewVisibility`] indicates whether the entity should be
extracted for rendering. This component is recomputed in every frame
in the [`PostUpdate`] schedule.

[^1]: If at all -- most components that go together with [`Visibility`]
already [require](bevy_ecs::component::Component#required-components) it,
so users only need to explicitly add it if they wish to override
the default value of [`Visibility::Inherited`].



