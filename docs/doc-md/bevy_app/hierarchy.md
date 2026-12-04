**bevy_app > hierarchy**

# Module: hierarchy

## Contents

**Structs**

- [`ValidateParentHasComponentPlugin`](#validateparenthascomponentplugin) - A plugin that verifies that [`Component`] `C` has parents that also have that component.
- [`ValidateParentHasComponentSystems`](#validateparenthascomponentsystems) - System set for systems added by [`ValidateParentHasComponentPlugin`].

---

## bevy_app::hierarchy::ValidateParentHasComponentPlugin

*Struct*

A plugin that verifies that [`Component`] `C` has parents that also have that component.

**Generic Parameters:**
- C

**Methods:**

- `fn in_schedule<impl ScheduleLabel>(label: impl Trait) -> Self` - Creates an instance of this plugin that inserts systems in the provided schedule.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut crate::App)`
- **Default**
  - `fn default() -> Self`



## bevy_app::hierarchy::ValidateParentHasComponentSystems

*Struct*

System set for systems added by [`ValidateParentHasComponentPlugin`].

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



