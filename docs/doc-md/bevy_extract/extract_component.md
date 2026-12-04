**bevy_extract > extract_component**

# Module: extract_component

## Contents

**Structs**

- [`ExtractComponentPlugin`](#extractcomponentplugin) - This plugin extracts the components into the sub world for synced

**Traits**

- [`ExtractComponent`](#extractcomponent) - Describes how a component gets extracted from the main app to a sub app.

---

## bevy_extract::extract_component::ExtractComponent

*Trait*

Describes how a component gets extracted from the main app to a sub app.

Therefore the component is transferred from the "app world" into the "sub
world" in the [`ExtractSchedule`] step. This functionality is enabled by
adding [`ExtractComponentPlugin`] with the component type.

The Out type is defined in [`SyncComponent`].

The marker type `F` is only used as a way to bypass the orphan rules. To
implement the trait for a foreign type you can use a local type as the
marker, e.g. the type of the plugin that calls [`ExtractComponentPlugin`].

**Methods:**

- `QueryData`: ECS [`ReadOnlyQueryData`] to fetch the components to extract.
- `QueryFilter`: Filters the entities with additional constraints.
- `Out`: The output from extraction, i.e. [`ExtractComponent::extract_component`].
- `extract_component`: Defines how the component is transferred into the "sub world".



## bevy_extract::extract_component::ExtractComponentPlugin

*Struct*

This plugin extracts the components into the sub world for synced
entities. To do so, it sets up the [`ExtractSchedule`] step for the
specified [`ExtractComponent`].

It also registers [`SyncComponentPlugin`](`crate::sync_component::SyncComponentPlugin`) to ensure the extracted components
are deleted if the main world components are removed.

The marker type `F` is only used as a way to bypass the orphan rules. To
implement the trait for a foreign type you can use a local type as the
marker, e.g. the type of the plugin that calls [`ExtractComponentPlugin`].

**Generic Parameters:**
- C
- L
- F

**Methods:**

- `fn extract_visible() -> Self`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



