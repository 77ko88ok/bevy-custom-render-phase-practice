**bevy_render > diagnostic > internal**

# Module: diagnostic::internal

## Contents

**Structs**

- [`DiagnosticsRecorder`](#diagnosticsrecorder) - Records diagnostics into [`QuerySet`]'s keeping track of the mapping between
- [`RenderDiagnostics`](#renderdiagnostics) - Resource which stores render diagnostics of the most recent frame.

**Enums**

- [`PassKind`](#passkind)

**Traits**

- [`Pass`](#pass)
- [`WritePipelineStatistics`](#writepipelinestatistics)
- [`WriteTimestamp`](#writetimestamp)

---

## bevy_render::diagnostic::internal::DiagnosticsRecorder

*Struct*

Records diagnostics into [`QuerySet`]'s keeping track of the mapping between
spans and indices to the corresponding entries in the [`QuerySet`].

**Tuple Struct**: `()`

**Methods:**

- `fn new(adapter_info: &RenderAdapterInfo, device: &RenderDevice, queue: &RenderQueue) -> DiagnosticsRecorder` - Creates the new `DiagnosticsRecorder`.
- `fn begin_frame(self: & mut Self)` - Begins recording diagnostics for a new frame.
- `fn resolve(self: & mut Self, encoder: & mut CommandEncoder)` - Copies data from [`QuerySet`]'s to a [`Buffer`], after which it can be downloaded to CPU.
- `fn finish_frame<impl FnOnce(RenderDiagnostics) + Send + Sync + 'static>(self: & mut Self, device: &RenderDevice, callback: impl Trait)` - Finishes recording diagnostics for the current frame.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **RecordDiagnostics**
  - `fn record_f32<N>(self: &Self, command_encoder: & mut CommandEncoder, buffer: &BufferSlice, name: N)`
  - `fn record_u32<N>(self: &Self, command_encoder: & mut CommandEncoder, buffer: &BufferSlice, name: N)`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`



## bevy_render::diagnostic::internal::Pass

*Trait*

**Methods:**

- `KIND`



## bevy_render::diagnostic::internal::PassKind

*Enum*

**Variants:**
- `Render`
- `Compute`



## bevy_render::diagnostic::internal::RenderDiagnostics

*Struct*

Resource which stores render diagnostics of the most recent frame.

**Tuple Struct**: `()`



## bevy_render::diagnostic::internal::WritePipelineStatistics

*Trait*

**Methods:**

- `begin_pipeline_statistics_query`
- `end_pipeline_statistics_query`



## bevy_render::diagnostic::internal::WriteTimestamp

*Trait*

**Methods:**

- `write_timestamp`



