**wgpu > util > belt**

# Module: util::belt

## Contents

**Structs**

- [`StagingBelt`](#stagingbelt) - Efficiently performs many buffer writes by sharing and reusing temporary buffers.

---

## wgpu::util::belt::StagingBelt

*Struct*

Efficiently performs many buffer writes by sharing and reusing temporary buffers.

Internally it uses a ring-buffer of staging buffers that are sub-allocated.
Its advantage over [`Queue::write_buffer_with()`] is that the individual allocations
are cheaper; `StagingBelt` is most useful when you are writing very many small pieces
of data. It can be understood as a sort of arena allocator.

Using a staging belt is slightly complicated, and generally goes as follows:
1. Use [`StagingBelt::write_buffer()`] or [`StagingBelt::allocate()`] to allocate
   buffer slices, then write your data to them.
2. Call [`StagingBelt::finish()`].
3. Submit all command encoders that were used in step 1.
4. Call [`StagingBelt::recall()`].

Alternatively, steps 2 and 4 can be combined into a single call to
[`StagingBelt::finish_and_recall_on_submit()`], which schedules the re-map
automatically when the encoder is submitted, so no explicit `recall()` is needed.

[`Queue::write_buffer_with()`]: crate::Queue::write_buffer_with

**Methods:**

- `fn new(device: Device, chunk_size: BufferAddress) -> Self` - Create a new staging belt.
- `fn new_with_buffer_usages(device: Device, chunk_size: BufferAddress, buffer_usages: BufferUsages) -> Self` - Create a new staging belt.
- `fn write_buffer(self: & mut Self, encoder: & mut CommandEncoder, target: &Buffer, offset: BufferAddress, size: BufferSize) -> BufferViewMut` - Allocate a staging belt slice of `size` to be copied into the `target` buffer
- `fn allocate(self: & mut Self, size: BufferSize, alignment: BufferSize) -> BufferSlice` - Allocate a staging belt slice with the given `size` and `alignment` and return it.
- `fn finish(self: & mut Self)` - Prepare currently mapped buffers for use in a submission.
- `fn recall(self: & mut Self)` - Recall all of the closed buffers back to be reused.
- `fn finish_and_recall_on_submit(self: & mut Self, encoder: &CommandEncoder)` - Convenience for [`StagingBelt::finish()`] followed by a deferred

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



