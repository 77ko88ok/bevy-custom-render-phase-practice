**wgpu_core > command > compute_command**

# Module: command::compute_command

## Contents

**Enums**

- [`ComputeCommand`](#computecommand) - cbindgen:ignore

**Type Aliases**

- [`ArcComputeCommand`](#arccomputecommand) - cbindgen:ignore

---

## wgpu_core::command::compute_command::ArcComputeCommand

*Type Alias*: `ComputeCommand<crate::command::ArcReferences>`

cbindgen:ignore



## wgpu_core::command::compute_command::ComputeCommand

*Enum*

cbindgen:ignore

**Generic Parameters:**
- R

**Variants:**
- `SetBindGroup{ index: u32, num_dynamic_offsets: usize, bind_group: Option<<R as >::BindGroup> }`
- `SetPipeline(<R as >::ComputePipeline)`
- `SetImmediate{ offset: u32, size_bytes: u32, values_offset: u32 }` - Set a range of immediates to values stored in `immediates_data`.
- `DispatchWorkgroups([u32; 3])`
- `DispatchWorkgroupsIndirect{ buffer: <R as >::Buffer, offset: wgt::BufferAddress }`
- `PushDebugGroup{ color: u32, len: usize }`
- `PopDebugGroup`
- `InsertDebugMarker{ color: u32, len: usize }`
- `WriteTimestamp{ query_set: <R as >::QuerySet, query_index: u32 }`
- `BeginPipelineStatisticsQuery{ query_set: <R as >::QuerySet, query_index: u32 }`
- `EndPipelineStatisticsQuery`
- `TransitionResources{ buffer_transitions: alloc::vec::Vec<wgt::BufferTransition<<R as >::Buffer>>, texture_transitions: alloc::vec::Vec<wgt::TextureTransition<<R as >::TextureView>> }`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



