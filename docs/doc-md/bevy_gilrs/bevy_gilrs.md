**bevy_gilrs**

# Module: bevy_gilrs

## Contents

**Structs**

- [`GilrsPlugin`](#gilrsplugin) - Plugin that provides gamepad handling to an [`App`].
- [`RumbleSystems`](#rumblesystems) - Updates the running gamepad rumble effects.

---

## bevy_gilrs::GilrsPlugin

*Struct*

Plugin that provides gamepad handling to an [`App`].

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_gilrs::RumbleSystems

*Struct*

Updates the running gamepad rumble effects.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



