**bevy_extract > sync_component**

# Module: sync_component

## Contents

**Structs**

- [`SyncComponentPlugin`](#synccomponentplugin) - Plugin that registers a component for automatic sync to the sub world. See [`SyncWorldPlugin`] for more information.

**Traits**

- [`SyncComponent`](#synccomponent) - Trait that links components from the main world with output components in

---

## bevy_extract::sync_component::SyncComponent

*Trait*

Trait that links components from the main world with output components in
the sub world. It is used by [`SyncComponentPlugin`].

The marker type `F` is only used as a way to bypass the orphan rules. To
implement the trait for a foreign type you can use a local type as the
marker, e.g. the type of the plugin that calls [`SyncComponentPlugin`].

[`ExtractComponent`]: crate::extract_component::ExtractComponent

**Methods:**

- `Target`: Describes what components should be removed from the sub world if the



## bevy_extract::sync_component::SyncComponentPlugin

*Struct*

Plugin that registers a component for automatic sync to the sub world. See [`SyncWorldPlugin`] for more information.

This plugin is automatically added by [`ExtractComponentPlugin`], and only needs to be added for manual extraction implementations.

The marker type `F` is only used as a way to bypass the orphan rules. To
implement the trait for a foreign type you can use a local type as the
marker, e.g. the type of the plugin that calls [`SyncComponentPlugin`].

# Implementation details

It adds [`SyncToSubWorld`] as a required component to make the [`SyncWorldPlugin`] aware of the component, and
handles cleanup of the component in the sub world when it is removed from an entity.

[`ExtractComponentPlugin`]: crate::extract_component::ExtractComponentPlugin
[`SyncWorldPlugin`]: crate::sync_world::SyncWorldPlugin

**Generic Parameters:**
- C
- L
- F

**Tuple Struct**: `()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



