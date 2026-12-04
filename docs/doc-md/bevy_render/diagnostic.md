**bevy_render > diagnostic**

# Module: diagnostic

## Contents

**Structs**

- [`PassSpanGuard`](#passspanguard) - Guard returned by [`RecordDiagnostics::pass_span`].
- [`RenderDiagnosticsPlugin`](#renderdiagnosticsplugin) - Enables collecting render diagnostics, such as CPU/GPU elapsed time per render pass,
- [`TimeSpanGuard`](#timespanguard) - Guard returned by [`RecordDiagnostics::time_span`].

**Functions**

- [`begin_diagnostics_frame`](#begin_diagnostics_frame) - Starts the diagnostics recorder for the frame.
- [`resolve_encoder`](#resolve_encoder) - Resolves the encoder used for diagnostic recording

**Traits**

- [`RecordDiagnostics`](#recorddiagnostics) - Allows recording diagnostic spans.

---

## bevy_render::diagnostic::PassSpanGuard

*Struct*

Guard returned by [`RecordDiagnostics::pass_span`].

Will panic on drop unless [`PassSpanGuard::end`] is called.

**Generic Parameters:**
- 'a
- R
- P

**Methods:**

- `fn end(self: Self, pass: & mut P)` - End the span. You have to provide the same pass which was used to begin the span.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_render::diagnostic::RecordDiagnostics

*Trait*

Allows recording diagnostic spans.

**Methods:**

- `time_span`: Begin a time span, which will record elapsed CPU and GPU time.
- `pass_span`: Begin a pass span, which will record elapsed CPU and GPU time,
- `record_f32`: Reads an `f32` from the specified buffer and uploads it as a diagnostic.
- `record_u32`: Reads a `u32` from the specified buffer and uploads it as a diagnostic.



## bevy_render::diagnostic::RenderDiagnosticsPlugin

*Struct*

Enables collecting render diagnostics, such as CPU/GPU elapsed time per render pass,
as well as pipeline statistics (number of primitives, number of shader invocations, etc).

To access the diagnostics, you can use the [`DiagnosticsStore`](bevy_diagnostic::DiagnosticsStore) resource,
add [`LogDiagnosticsPlugin`](bevy_diagnostic::LogDiagnosticsPlugin), or use [Tracy](https://github.com/bevyengine/bevy/blob/main/docs/profiling.md#tracy-renderqueue).

To record diagnostics in your own passes:
 1. First, obtain the diagnostic recorder using [`RenderContext::diagnostic_recorder`](crate::renderer::RenderContext::diagnostic_recorder).

    It won't do anything unless [`RenderDiagnosticsPlugin`] is present,
    so you're free to omit `#[cfg]` clauses.
    ```ignore
    let diagnostics = render_context.diagnostic_recorder();
    ```
 2. Begin the span inside a command encoder, or a render/compute pass encoder.
    ```ignore
    let time_span = diagnostics.time_span(render_context.command_encoder(), "shadows");
    ```
 3. End the span, providing the encoder (or the same render/compute pass).
    ```ignore
    time_span.end(render_context.command_encoder());
    ```

# Supported platforms
Timestamp queries and pipeline statistics are currently supported only on Vulkan and DX12.
On other platforms (Metal, WebGPU, WebGL2) only CPU time will be recorded.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_render::diagnostic::TimeSpanGuard

*Struct*

Guard returned by [`RecordDiagnostics::time_span`].

Will panic on drop unless [`TimeSpanGuard::end`] is called.

**Generic Parameters:**
- 'a
- R
- E

**Methods:**

- `fn end(self: Self, encoder: & mut E)` - End the span.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_render::diagnostic::begin_diagnostics_frame

*Function*

Starts the diagnostics recorder for the frame.

```rust
fn begin_diagnostics_frame(recorder: bevy_ecs::ResMut<DiagnosticsRecorder>)
```



## bevy_render::diagnostic::resolve_encoder

*Function*

Resolves the encoder used for diagnostic recording

```rust
fn resolve_encoder(recorder: bevy_ecs::ResMut<DiagnosticsRecorder>, render_device: bevy_ecs::Res<crate::renderer::RenderDevice>, pending_buffers: bevy_ecs::ResMut<crate::PendingCommandBuffers>)
```



