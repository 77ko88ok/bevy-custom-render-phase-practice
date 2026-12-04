**bevy_app > plugin_group > PluginGroupBuilder**

# Module: plugin_group::PluginGroupBuilder

## Contents

**Functions**

- [`add_after`](#add_after) - Adds a [`Plugin`] in this [`PluginGroupBuilder`] after the plugin of type `Target`.
- [`add_before`](#add_before) - Adds a [`Plugin`] in this [`PluginGroupBuilder`] before the plugin of type `Target`.
- [`disable`](#disable) - Disables a [`Plugin`], preventing it from being added to the [`App`] with the rest of the
- [`enable`](#enable) - Enables a [`Plugin`].

---

## bevy_app::plugin_group::PluginGroupBuilder::add_after

*Function*

Adds a [`Plugin`] in this [`PluginGroupBuilder`] after the plugin of type `Target`.

If the plugin was already the group, it is removed from its previous place.

# Panics

Panics if `Target` is not already in this [`PluginGroupBuilder`].

```rust
fn add_after<Target, impl Plugin>(self: Self, plugin: impl Trait) -> Self
```



## bevy_app::plugin_group::PluginGroupBuilder::add_before

*Function*

Adds a [`Plugin`] in this [`PluginGroupBuilder`] before the plugin of type `Target`.

If the plugin was already the group, it is removed from its previous place.

# Panics

Panics if `Target` is not already in this [`PluginGroupBuilder`].

```rust
fn add_before<Target, impl Plugin>(self: Self, plugin: impl Trait) -> Self
```



## bevy_app::plugin_group::PluginGroupBuilder::disable

*Function*

Disables a [`Plugin`], preventing it from being added to the [`App`] with the rest of the
[`PluginGroup`]. The disabled [`Plugin`] keeps its place in the [`PluginGroup`], so it can
still be used for ordering with [`add_before`](Self::add_before) or
[`add_after`](Self::add_after), or it can be [re-enabled](Self::enable). If there are no
plugins of type `T` in this group, it will panic.

```rust
fn disable<T>(self: Self) -> Self
```



## bevy_app::plugin_group::PluginGroupBuilder::enable

*Function*

Enables a [`Plugin`].

[`Plugin`]s within a [`PluginGroup`] are enabled by default. This function is used to
opt back in to a [`Plugin`] after [disabling](Self::disable) it. If there are no plugins
of type `T` in this group, it will panic.

```rust
fn enable<T>(self: Self) -> Self
```



