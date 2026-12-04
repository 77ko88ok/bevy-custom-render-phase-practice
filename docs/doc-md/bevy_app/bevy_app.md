**bevy_app**

# Module: bevy_app

## Contents

**Modules**

- [`prelude`](#prelude) - The app prelude.

**Macros**

- [`plugin_group`](#plugin_group) - A macro for generating a well-documented [`PluginGroup`] from a list of [`Plugin`] paths.

---

## bevy_app::plugin_group

*Declarative Macro*

A macro for generating a well-documented [`PluginGroup`] from a list of [`Plugin`] paths.

Every plugin must implement the [`Default`] trait.

# Example

```
# use bevy_app::*;
#
# mod velocity {
#     use bevy_app::*;
#     #[derive(Default)]
#     pub struct VelocityPlugin;
#     impl Plugin for VelocityPlugin { fn build(&self, _: &mut App) {} }
# }
#
# mod collision {
#     pub mod capsule {
#         use bevy_app::*;
#         #[derive(Default)]
#         pub struct CapsuleCollisionPlugin;
#         impl Plugin for CapsuleCollisionPlugin { fn build(&self, _: &mut App) {} }
#     }
# }
#
# #[derive(Default)]
# pub struct TickratePlugin;
# impl Plugin for TickratePlugin { fn build(&self, _: &mut App) {} }
#
# pub fn bullet_time_plugin(_: &mut App) {}
#
# mod features {
#   use bevy_app::*;
#   #[derive(Default)]
#   pub struct ForcePlugin;
#   impl Plugin for ForcePlugin { fn build(&self, _: &mut App) {} }
#
#   pub fn force_debug_plugin(_: &mut App) {}
# }
#
# mod web {
#   use bevy_app::*;
#   #[derive(Default)]
#   pub struct WebCompatibilityPlugin;
#   impl Plugin for WebCompatibilityPlugin { fn build(&self, _: &mut App) {} }
# }
#
# mod audio {
#   use bevy_app::*;
#   #[derive(Default)]
#   pub struct AudioPlugins;
#   impl PluginGroup for AudioPlugins {
#     fn build(self) -> PluginGroupBuilder {
#       PluginGroupBuilder::start::<Self>()
#     }
#   }
# }
#
# mod internal {
#   use bevy_app::*;
#   #[derive(Default)]
#   pub struct InternalPlugin;
#   impl Plugin for InternalPlugin { fn build(&self, _: &mut App) {} }
#
#   pub fn internal_plugin(_: &mut App) {}
# }
#
plugin_group! {
    /// Doc comments and annotations are supported: they will be added to the generated plugin
    /// group.
    #[derive(Debug)]
    pub struct PhysicsPlugins {
        // If referencing a plugin within the same module, you must prefix it with a colon `:`.
        :TickratePlugin,
        // If referencing a plugin within a different module, there must be three colons `:::`
        // between the final module and the plugin name.
        collision::capsule:::CapsuleCollisionPlugin,
        velocity:::VelocityPlugin,
        // If you feature-flag a plugin, it will be automatically documented. There can only be
        // one automatically documented feature flag, and it must be first. All other
        // `#[cfg()]` attributes must be wrapped by `#[custom()]`.
        #[cfg(feature = "external_forces")]
        features:::ForcePlugin,
        // More complicated `#[cfg()]`s and annotations are not supported by automatic doc
        // generation, in which case you must wrap it in `#[custom()]`.
        #[custom(cfg(target_arch = "wasm32"))]
        web:::WebCompatibilityPlugin,
        // You can nest `PluginGroup`s within other `PluginGroup`s, you just need the
        // `#[plugin_group]` attribute.
        #[plugin_group]
        audio:::AudioPlugins,
        // You can hide plugins from documentation. Due to macro limitations, hidden plugins
        // must be after all other plugins.
        #[doc(hidden)]
        internal:::InternalPlugin,
        // Can end with a "fn block" for plugin function members of the group.
        @fn {
            :bullet_time_plugin,
            #[cfg(feature = "external_forces")]
            features:::force_debug_plugin,
            #[doc(hidden)]
            internal:::internal_plugin,
        }
    }
    /// You may add doc comments after the plugin group as well. They will be appended after
    /// the documented list of plugins.
}
```

```rust
macro_rules! plugin_group {
    {
        $(#[$group_meta:meta])*
        $vis:vis struct $group:ident {
            $(
                $(#[cfg(feature = $plugin_feature:literal)])?
                $(#[custom($plugin_meta:meta)])*
                $($plugin_path:ident::)* : $plugin_name:ident
            ),*
            $(
                $(,)?$(
                    #[plugin_group]
                    $(#[cfg(feature = $plugin_group_feature:literal)])?
                    $(#[custom($plugin_group_meta:meta)])*
                    $($plugin_group_path:ident::)* : $plugin_group_name:ident
                ),+
            )?
            $(
                $(,)?$(
                    #[doc(hidden)]
                    $(#[cfg(feature = $hidden_plugin_feature:literal)])?
                    $(#[custom($hidden_plugin_meta:meta)])*
                    $($hidden_plugin_path:ident::)* : $hidden_plugin_name:ident
                ),+
            )?
            $(
                $(,)? @fn {
                    $(
                        $(#[cfg(feature = $fn_plugin_feature:literal)])?
                        $(#[custom($fn_plugin_meta:meta)])*
                        $($fn_plugin_path:ident::)* : $fn_plugin_name:ident
                    ),*
                    $(
                        $(,)?$(
                            #[doc(hidden)]
                            $(#[cfg(feature = $fn_hidden_plugin_feature:literal)])?
                            $(#[custom($fn_hidden_plugin_meta:meta)])*
                            $($fn_hidden_plugin_path:ident::)* : $fn_hidden_plugin_name:ident
                        ),+
                    )?
                    $(,)?
                }
            )?

            $(,)?
        }
        $($(#[doc = $post_doc:literal])+)?
    } => { ... };
}
```



## Module: prelude

The app prelude.

This includes the most common types in this crate, re-exported for your convenience.



