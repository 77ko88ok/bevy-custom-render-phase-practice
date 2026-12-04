**bevy_scene**

# Module: bevy_scene

## Contents

**Modules**

- [`macro_utils`](#macro_utils) - Functionality used by the [`bsn!`] macro.
- [`prelude`](#prelude) - The Bevy Scene prelude.

**Structs**

- [`Ready`](#ready) - An [`Event`] triggered for each entity in a scene after it (and all of its children) have been fully spawned.
- [`ScenePlugin`](#sceneplugin) - Adds support for spawning Bevy Scenes. See [`Scene`], [`SceneList`], [`ScenePatch`], and the [`bsn!`] macro for more information.

---

## bevy_scene::Ready

*Struct*

An [`Event`] triggered for each entity in a scene after it (and all of its children) have been fully spawned.
This will only be triggered when a scene (and its dependencies) have been fully loaded.

**Fields:**
- `entity: Entity` - The "ready" entity.

**Traits:** Event, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **EntityEvent**
  - `fn event_target(self: &Self) -> bevy_ecs::entity::Entity`



## bevy_scene::ScenePlugin

*Struct*

Adds support for spawning Bevy Scenes. See [`Scene`], [`SceneList`], [`ScenePatch`], and the [`bsn!`] macro for more information.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## Module: macro_utils

Functionality used by the [`bsn!`] macro.



## Module: prelude

The Bevy Scene prelude.

This includes the most common types in this crate, re-exported for your convenience.



