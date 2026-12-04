**bevy_diagnostic > log_diagnostics_plugin**

# Module: log_diagnostics_plugin

## Contents

**Structs**

- [`LogDiagnosticsPlugin`](#logdiagnosticsplugin) - An App Plugin that logs diagnostics to the console.
- [`LogDiagnosticsState`](#logdiagnosticsstate) - State used by the [`LogDiagnosticsPlugin`]

---

## bevy_diagnostic::log_diagnostics_plugin::LogDiagnosticsPlugin

*Struct*

An App Plugin that logs diagnostics to the console.

Diagnostics are collected by plugins such as
[`FrameTimeDiagnosticsPlugin`](crate::FrameTimeDiagnosticsPlugin)
or can be provided by the user.

When no diagnostics are provided, this plugin does nothing.

**Fields:**
- `debug: bool` - If `true` then the `Debug` representation of each `Diagnostic` is logged.
- `wait_duration: core::time::Duration` - Time to wait between logging diagnostics and logging them again.
- `filter: Option<bevy_platform::collections::HashSet<super::DiagnosticPath>>` - If `Some` then only these diagnostics are logged.

**Methods:**

- `fn filtered(filter: HashSet<DiagnosticPath>) -> Self` - Filter logging to only the paths in `filter`.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_diagnostic::log_diagnostics_plugin::LogDiagnosticsState

*Struct*

State used by the [`LogDiagnosticsPlugin`]

**Methods:**

- `fn set_timer_duration(self: & mut Self, duration: Duration)` - Sets a new duration for the log timer
- `fn add_filter(self: & mut Self, diagnostic_path: DiagnosticPath) -> bool` - Add a filter to the log state, returning `true` if the [`DiagnosticPath`]
- `fn extend_filter<impl IntoIterator<Item = DiagnosticPath>>(self: & mut Self, iter: impl Trait)` - Extends the filter of the log state with multiple [`DiagnosticPaths`](DiagnosticPath)
- `fn remove_filter(self: & mut Self, diagnostic_path: &DiagnosticPath) -> bool` - Removes a filter from the log state, returning `true` if it was present
- `fn clear_filter(self: & mut Self)` - Clears the filters of the log state
- `fn enable_filtering(self: & mut Self)` - Enables filtering with empty filters
- `fn disable_filtering(self: & mut Self)` - Disables filtering

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



