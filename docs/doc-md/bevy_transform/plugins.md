**bevy_transform > plugins**

# Module: plugins

## Contents

**Structs**

- [`TransformPlugin`](#transformplugin) - The base plugin for handling [`Transform`](crate::components::Transform) components

**Enums**

- [`TransformSystems`](#transformsystems) - Set enum for the systems relating to transform propagation

---

## bevy_transform::plugins::TransformPlugin

*Struct*

The base plugin for handling [`Transform`](crate::components::Transform) components

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_transform::plugins::TransformSystems

*Enum*

Set enum for the systems relating to transform propagation

**Variants:**
- `Propagate` - Propagates changes in transform to children's [`GlobalTransform`]

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



