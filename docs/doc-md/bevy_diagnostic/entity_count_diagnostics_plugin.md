**bevy_diagnostic > entity_count_diagnostics_plugin**

# Module: entity_count_diagnostics_plugin

## Contents

**Structs**

- [`EntityCountDiagnosticsPlugin`](#entitycountdiagnosticsplugin) - Adds "entity count" diagnostic to an App.

---

## bevy_diagnostic::entity_count_diagnostics_plugin::EntityCountDiagnosticsPlugin

*Struct*

Adds "entity count" diagnostic to an App.

# See also

[`LogDiagnosticsPlugin`](crate::LogDiagnosticsPlugin) to output diagnostics to the console.

**Fields:**
- `max_history_length: usize` - The total number of values to keep.

**Methods:**

- `fn diagnostic_system(diagnostics: Diagnostics, entities: &Entities)` - Updates entity count measurement.
- `fn new(max_history_length: usize) -> Self` - Creates a new `EntityCountDiagnosticsPlugin` with the specified `max_history_length`.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



