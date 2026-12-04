**bevy_app > plugin**

# Module: plugin

## Contents

**Enums**

- [`PluginsState`](#pluginsstate) - Plugins state in the application

**Traits**

- [`Plugin`](#plugin) - A collection of Bevy app logic and configuration.
- [`Plugins`](#plugins) - Types that represent a set of [`Plugin`]s.

---

## bevy_app::plugin::Plugin

*Trait*

A collection of Bevy app logic and configuration.

Plugins configure an [`App`]. When an [`App`] registers a plugin,
the plugin's [`Plugin::build`] function is run. By default, a plugin
can only be added once to an [`App`].

If the plugin may need to be added twice or more, the function [`is_unique()`](Self::is_unique)
should be overridden to return `false`. Plugins are considered duplicate if they have the same
[`name()`](Self::name). The default `name()` implementation returns the type name, which means
generic plugins with different type parameters will not be considered duplicates.

## Lifecycle of a plugin

When adding a plugin to an [`App`]:
* the app calls [`Plugin::build`] immediately, and register the plugin
* once the app started, it will wait for all registered [`Plugin::ready`] to return `true`
* it will then call all registered [`Plugin::finish`]
* and call all registered [`Plugin::cleanup`]

## Defining a plugin.

Most plugins are simply functions that add configuration to an [`App`].

```
# use bevy_app::{App, Update};
App::new().add_plugins(my_plugin).run();

// This function implements `Plugin`, along with every other `fn(&mut App)`.
pub fn my_plugin(app: &mut App) {
    app.add_systems(Update, hello_world);
}
# fn hello_world() {}
```

For more advanced use cases, the `Plugin` trait can be implemented manually for a type.

```
# use bevy_app::*;
pub struct AccessibilityPlugin {
    pub flicker_damping: bool,
    // ...
}

impl Plugin for AccessibilityPlugin {
    fn build(&self, app: &mut App) {
        if self.flicker_damping {
            app.add_systems(PostUpdate, damp_flickering);
        }
    }
}
# fn damp_flickering() {}
```

**Methods:**

- `build`: Configures the [`App`] to which this plugin is added.
- `ready`: Has the plugin finished its setup? This can be useful for plugins that need something
- `finish`: Finish adding this plugin to the [`App`], once all plugins registered are ready. This can
- `cleanup`: Runs after all plugins are built and finished, but before the app schedule is executed.
- `name`: Configures a name for the [`Plugin`] which is primarily used for checking plugin
- `is_unique`: If the plugin can be meaningfully instantiated several times in an [`App`],



## bevy_app::plugin::Plugins

*Trait*

Types that represent a set of [`Plugin`]s.

This is implemented for all types which implement [`Plugin`],
[`PluginGroup`](super::PluginGroup), and tuples over [`Plugins`].



## bevy_app::plugin::PluginsState

*Enum*

Plugins state in the application

**Variants:**
- `Adding` - Plugins are being added.
- `Ready` - All plugins already added are ready.
- `Finished` - Finish has been executed for all plugins added.
- `Cleaned` - Cleanup has been executed for all plugins added.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



