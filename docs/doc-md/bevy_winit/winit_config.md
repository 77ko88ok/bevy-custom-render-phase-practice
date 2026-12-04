**bevy_winit > winit_config**

# Module: winit_config

## Contents

**Structs**

- [`WinitSettings`](#winitsettings) - Settings for the [`WinitPlugin`](super::WinitPlugin).

**Enums**

- [`UpdateMode`](#updatemode) - Determines how frequently an [`App`](bevy_app::App) should update.

---

## bevy_winit::winit_config::UpdateMode

*Enum*

Determines how frequently an [`App`](bevy_app::App) should update.

**Note:** This setting is independent of VSync. VSync is controlled by a window's
[`PresentMode`](bevy_window::PresentMode) setting. If an app can update faster than the refresh
rate, but VSync is enabled, the update rate will be indirectly limited by the renderer.

**Variants:**
- `Continuous` - The [`App`](bevy_app::App) will update over and over, as fast as it possibly can, until an
- `Reactive{ wait: core::time::Duration, react_to_device_events: bool, react_to_user_events: bool, react_to_window_events: bool }` - The [`App`](bevy_app::App) will update in response to the following, until an

**Methods:**

- `fn reactive(wait: Duration) -> Self` - Reactive mode, will update the app for any kind of event
- `fn reactive_low_power(wait: Duration) -> Self` - Low power mode

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_winit::winit_config::WinitSettings

*Struct*

Settings for the [`WinitPlugin`](super::WinitPlugin).

**Fields:**
- `focused_mode: UpdateMode` - Determines how frequently the application can update when it has focus.
- `unfocused_mode: UpdateMode` - Determines how frequently the application can update when it's out of focus.

**Methods:**

- `fn game() -> Self` - Default settings for games.
- `fn desktop_app() -> Self` - Default settings for desktop applications.
- `fn mobile() -> Self` - Default settings for mobile.
- `fn continuous() -> Self` - The application will update as fast possible.
- `fn update_mode(self: &Self, focused: bool) -> UpdateMode` - Returns the current [`UpdateMode`].

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



