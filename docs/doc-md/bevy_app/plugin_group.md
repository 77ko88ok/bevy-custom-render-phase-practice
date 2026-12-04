**bevy_app > plugin_group**

# Module: plugin_group

## Contents

**Structs**

- [`PluginGroupBuilder`](#plugingroupbuilder) - Facilitates the creation and configuration of a [`PluginGroup`].

**Traits**

- [`PluginGroup`](#plugingroup) - Combines multiple [`Plugin`]s into a single unit.

---

## bevy_app::plugin_group::PluginGroup

*Trait*

Combines multiple [`Plugin`]s into a single unit.

If you want an easier, but slightly more restrictive, method of implementing this trait, you
may be interested in the [`plugin_group!`] macro.

**Methods:**

- `build`: Configures the [`Plugin`]s that are to be added.
- `name`: Configures a name for the [`PluginGroup`] which is primarily used for debugging.
- `set`: Sets the value of the given [`Plugin`], if it exists



## bevy_app::plugin_group::PluginGroupBuilder

*Struct*

Facilitates the creation and configuration of a [`PluginGroup`].

Provides a build ordering to ensure that [`Plugin`]s which produce/require a [`Resource`](bevy_ecs::resource::Resource)
are built before/after dependent/depending [`Plugin`]s. [`Plugin`]s inside the group
can be disabled, enabled or reordered.

**Methods:**

- `fn start<PG>() -> Self` - Start a new builder for the [`PluginGroup`].
- `fn contains<T>(self: &Self) -> bool` - Checks if the [`PluginGroupBuilder`] contains the given [`Plugin`].
- `fn enabled<T>(self: &Self) -> bool` - Returns `true` if the [`PluginGroupBuilder`] contains the given [`Plugin`] and it's enabled.
- `fn set<T>(self: Self, plugin: T) -> Self` - Sets the value of the given [`Plugin`], if it exists.
- `fn try_set<T>(self: Self, plugin: T) -> Result<Self, (Self, T)>` - Tries to set the value of the given [`Plugin`], if it exists.
- `fn add<T>(self: Self, plugin: T) -> Self` - Adds the plugin [`Plugin`] at the end of this [`PluginGroupBuilder`]. If the plugin was
- `fn try_add<T>(self: Self, plugin: T) -> Result<Self, (Self, T)>` - Attempts to add the plugin [`Plugin`] at the end of this [`PluginGroupBuilder`].
- `fn add_group<impl PluginGroup>(self: Self, group: impl Trait) -> Self` - Adds a [`PluginGroup`] at the end of this [`PluginGroupBuilder`]. If the plugin was
- `fn add_before<Target, impl Plugin>(self: Self, plugin: impl Trait) -> Self` - Adds a [`Plugin`] in this [`PluginGroupBuilder`] before the plugin of type `Target`.
- `fn try_add_before<Target, Insert>(self: Self, plugin: Insert) -> Result<Self, (Self, Insert)>` - Adds a [`Plugin`] in this [`PluginGroupBuilder`] before the plugin of type `Target`.
- `fn try_add_before_overwrite<Target, Insert>(self: Self, plugin: Insert) -> Result<Self, (Self, Insert)>` - Adds a [`Plugin`] in this [`PluginGroupBuilder`] before the plugin of type `Target`.
- `fn add_after<Target, impl Plugin>(self: Self, plugin: impl Trait) -> Self` - Adds a [`Plugin`] in this [`PluginGroupBuilder`] after the plugin of type `Target`.
- `fn try_add_after<Target, Insert>(self: Self, plugin: Insert) -> Result<Self, (Self, Insert)>` - Adds a [`Plugin`] in this [`PluginGroupBuilder`] after the plugin of type `Target`.
- `fn try_add_after_overwrite<Target, Insert>(self: Self, plugin: Insert) -> Result<Self, (Self, Insert)>` - Adds a [`Plugin`] in this [`PluginGroupBuilder`] after the plugin of type `Target`.
- `fn enable<T>(self: Self) -> Self` - Enables a [`Plugin`].
- `fn disable<T>(self: Self) -> Self` - Disables a [`Plugin`], preventing it from being added to the [`App`] with the rest of the
- `fn finish(self: Self, app: & mut App)` - Consumes the [`PluginGroupBuilder`] and [builds](Plugin::build) the contained [`Plugin`]s

**Trait Implementations:**

- **PluginGroup**
  - `fn build(self: Self) -> PluginGroupBuilder`



