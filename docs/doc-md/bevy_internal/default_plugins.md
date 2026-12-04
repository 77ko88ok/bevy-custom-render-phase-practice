**bevy_internal > default_plugins**

# Module: default_plugins

## Contents

**Structs**

- [`DefaultPlugins`](#defaultplugins) - This plugin group will add all the default plugins for a *Bevy* application:
- [`MinimalPlugins`](#minimalplugins) - This plugin group will add the minimal plugins for a *Bevy* application:

---

## bevy_internal::default_plugins::DefaultPlugins

*Struct*

This plugin group will add all the default plugins for a *Bevy* application:

- [`PanicHandlerPlugin`](bevy_app::PanicHandlerPlugin)
- [`LogPlugin`](bevy_log::LogPlugin) - with feature `bevy_log`
- [`TaskPoolPlugin`](bevy_app::TaskPoolPlugin)
- [`FrameCountPlugin`](bevy_diagnostic::FrameCountPlugin)
- [`TimePlugin`](bevy_time::TimePlugin)
- [`TransformPlugin`](bevy_transform::TransformPlugin)
- [`DiagnosticsPlugin`](bevy_diagnostic::DiagnosticsPlugin)
- [`InputPlugin`](bevy_input::InputPlugin)
- [`InputFocusPlugin`](bevy_input_focus::InputFocusPlugin) - with feature `bevy_input_focus`
- [`InputDispatchPlugin`](bevy_input_focus::InputDispatchPlugin) - with feature `bevy_input_focus`
- [`ScheduleRunnerPlugin`](bevy_app::ScheduleRunnerPlugin)
- [`WindowPlugin`](bevy_window::WindowPlugin) - with feature `bevy_window`
- [`AccessibilityPlugin`](bevy_a11y::AccessibilityPlugin) - with feature `bevy_window`
- [`TerminalCtrlCHandlerPlugin`](bevy_app::TerminalCtrlCHandlerPlugin) - with feature `std`
- [`WebAssetPlugin`](bevy_asset::io::web::WebAssetPlugin) - with feature `bevy_asset`
- [`AssetPlugin`](bevy_asset::AssetPlugin) - with feature `bevy_asset`
- [`WorldSerializationPlugin`](bevy_world_serialization::WorldSerializationPlugin) - with feature `bevy_world_serialization`
- [`ScenePlugin`](bevy_scene::ScenePlugin) - with feature `bevy_scene`
- [`WinitPlugin`](bevy_winit::WinitPlugin) - with feature `bevy_winit`
- [`DlssInitPlugin`](bevy_anti_alias::dlss::DlssInitPlugin)
- [`RenderPlugin`](bevy_render::RenderPlugin) - with feature `bevy_render`
- [`ImagePlugin`](bevy_image::ImagePlugin) - with feature `bevy_image`
- [`MeshPlugin`](bevy_mesh::MeshPlugin) - with feature `bevy_mesh`
- [`CameraPlugin`](bevy_camera::CameraPlugin) - with feature `bevy_camera`
- [`LightPlugin`](bevy_light::LightPlugin) - with feature `bevy_light`
- [`PipelinedRenderingPlugin`](bevy_render::pipelined_rendering::PipelinedRenderingPlugin) - with feature `bevy_render`
- [`CorePipelinePlugin`](bevy_core_pipeline::CorePipelinePlugin) - with feature `bevy_core_pipeline`
- [`PostProcessPlugin`](bevy_post_process::PostProcessPlugin) - with feature `bevy_post_process`
- [`AntiAliasPlugin`](bevy_anti_alias::AntiAliasPlugin) - with feature `bevy_anti_alias`
- [`SpritePlugin`](bevy_sprite::SpritePlugin) - with feature `bevy_sprite`
- [`SpriteRenderPlugin`](bevy_sprite_render::SpriteRenderPlugin) - with feature `bevy_sprite_render`
- [`ClipboardPlugin`](bevy_clipboard::ClipboardPlugin) - with feature `bevy_clipboard`
- [`TextPlugin`](bevy_text::TextPlugin) - with feature `bevy_text`
- [`UiPlugin`](bevy_ui::UiPlugin) - with feature `bevy_ui`
- [`UiRenderPlugin`](bevy_ui_render::UiRenderPlugin) - with feature `bevy_ui_render`
- [`GltfPlugin`](bevy_gltf::GltfPlugin) - with feature `bevy_gltf`
- [`PbrPlugin`](bevy_pbr::PbrPlugin) - with feature `bevy_pbr`
- [`AudioPlugin`](bevy_audio::AudioPlugin) - with feature `bevy_audio`
- [`GilrsPlugin`](bevy_gilrs::GilrsPlugin) - with feature `bevy_gilrs`
- [`AnimationPlugin`](bevy_animation::AnimationPlugin) - with feature `bevy_animation`
- [`GizmoPlugin`](bevy_gizmos::GizmoPlugin) - with feature `bevy_gizmos`
- [`GizmoRenderPlugin`](bevy_gizmos_render::GizmoRenderPlugin) - with feature `bevy_gizmos_render`
- [`StatesPlugin`](bevy_state::app::StatesPlugin) - with feature `bevy_state`
- [`CiTestingPlugin`](bevy_dev_tools::ci_testing::CiTestingPlugin) - with feature `bevy_ci_testing`
- [`RenderDebugOverlayPlugin`](bevy_dev_tools::render_debug::RenderDebugOverlayPlugin) - with feature `render_dev_tools`
- [`HotPatchPlugin`](bevy_app::hotpatch::HotPatchPlugin) - with feature `hotpatching`
- [`UiWidgetsPlugins`](bevy_ui_widgets::UiWidgetsPlugins) - with feature `bevy_ui_widgets`
- [`DefaultPickingPlugins`](bevy_picking::DefaultPickingPlugins) - with feature `bevy_picking`

[`DefaultPlugins`] obeys *Cargo* *feature* flags. Users may exert control over this plugin group
by disabling `default-features` in their `Cargo.toml` and enabling only those features
that they wish to use.

[`DefaultPlugins`] contains all the plugins typically required to build
a *Bevy* application which includes a *window* and presentation components.
For the absolute minimum number of plugins needed to run a Bevy application, see [`MinimalPlugins`].

**Unit Struct**

**Trait Implementations:**

- **PluginGroup**
  - `fn build(self: Self) -> $crate::PluginGroupBuilder`



## bevy_internal::default_plugins::MinimalPlugins

*Struct*

This plugin group will add the minimal plugins for a *Bevy* application:

- [`TaskPoolPlugin`](bevy_app::TaskPoolPlugin)
- [`FrameCountPlugin`](bevy_diagnostic::FrameCountPlugin)
- [`TimePlugin`](bevy_time::TimePlugin)
- [`ScheduleRunnerPlugin`](bevy_app::ScheduleRunnerPlugin)
- [`CiTestingPlugin`](bevy_dev_tools::ci_testing::CiTestingPlugin) - with feature `bevy_ci_testing`

This plugin group represents the absolute minimum, bare-bones, bevy application.
Use this if you want to have absolute control over the plugins used.

It includes a [schedule runner (`ScheduleRunnerPlugin`)](crate::app::ScheduleRunnerPlugin)
to provide functionality that would otherwise be driven by a windowed application's
*event loop* or *message loop*.

By default, this loop will run as fast as possible, which can result in high CPU usage.
You can add a delay using [`run_loop`](crate::app::ScheduleRunnerPlugin::run_loop),
or remove the loop using [`run_once`](crate::app::ScheduleRunnerPlugin::run_once).
# Example:
```rust, no_run
# use std::time::Duration;
# use bevy_app::{App, PluginGroup, ScheduleRunnerPlugin};
# use bevy_internal::MinimalPlugins;
App::new().add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(
    // Run 60 times per second.
    Duration::from_secs_f64(1.0 / 60.0),
))).run();

**Unit Struct**

**Trait Implementations:**

- **PluginGroup**
  - `fn build(self: Self) -> $crate::PluginGroupBuilder`



