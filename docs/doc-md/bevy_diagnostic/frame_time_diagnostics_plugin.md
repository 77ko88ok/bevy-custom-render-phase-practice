**bevy_diagnostic > frame_time_diagnostics_plugin**

# Module: frame_time_diagnostics_plugin

## Contents

**Structs**

- [`FrameTimeDiagnosticsPlugin`](#frametimediagnosticsplugin) - Adds "frame time" diagnostic to an App, specifically "frame time", "fps" and "frame count"

---

## bevy_diagnostic::frame_time_diagnostics_plugin::FrameTimeDiagnosticsPlugin

*Struct*

Adds "frame time" diagnostic to an App, specifically "frame time", "fps" and "frame count"

# See also

[`LogDiagnosticsPlugin`](crate::LogDiagnosticsPlugin) to output diagnostics to the console.

**Fields:**
- `max_history_length: usize` - The total number of values to keep for averaging.
- `smoothing_factor: f64` - The smoothing factor for the exponential moving average. Usually `2.0 / (history_length + 1.0)`.

**Methods:**

- `fn new(max_history_length: usize) -> Self` - Creates a new `FrameTimeDiagnosticsPlugin` with the specified `max_history_length` and a
- `fn diagnostic_system(diagnostics: Diagnostics, time: Res<Time<Real>>, frame_count: Res<FrameCount>)` - Updates frame count, frame time and fps measurements.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



