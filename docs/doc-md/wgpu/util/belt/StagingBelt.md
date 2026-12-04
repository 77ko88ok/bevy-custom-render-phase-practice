**wgpu > util > belt > StagingBelt**

# Module: util::belt::StagingBelt

## Contents

**Functions**

- [`allocate`](#allocate) - Allocate a staging belt slice with the given `size` and `alignment` and return it.
- [`finish`](#finish) - Prepare currently mapped buffers for use in a submission.
- [`finish_and_recall_on_submit`](#finish_and_recall_on_submit) - Convenience for [`StagingBelt::finish()`] followed by a deferred
- [`new`](#new) - Create a new staging belt.
- [`recall`](#recall) - Recall all of the closed buffers back to be reused.
- [`write_buffer`](#write_buffer) - Allocate a staging belt slice of `size` to be copied into the `target` buffer

---

## wgpu::util::belt::StagingBelt::allocate

*Function*

Allocate a staging belt slice with the given `size` and `alignment` and return it.

`size` must be a multiple of [`COPY_BUFFER_ALIGNMENT`]
(as is required by the underlying buffer operations).

To use this slice, call [`BufferSlice::get_mapped_range_mut()`] and write your data into
that [`BufferViewMut`].
(The view must be dropped before [`StagingBelt::finish()`] is called.)

You can then record your own GPU commands to perform with the slice,
such as copying it to a texture (whereas
[`StagingBelt::write_buffer()`] can only write to other buffers).
All commands involving this slice must be submitted after
[`StagingBelt::finish()`] is called and before [`StagingBelt::recall()`] is called.

If the `size` is greater than the space available in any free internal buffer, a new buffer
will be allocated for it. Therefore, the `chunk_size` passed to [`StagingBelt::new()`]
should ideally be larger than every such size.

The chosen slice will be positioned within the buffer at a multiple of `alignment`,
which may be used to meet alignment requirements for the operation you wish to perform
with the slice. This does not necessarily affect the alignment of the [`BufferViewMut`].

```rust
fn allocate(self: & mut Self, size: BufferSize, alignment: BufferSize) -> BufferSlice
```



## wgpu::util::belt::StagingBelt::finish

*Function*

Prepare currently mapped buffers for use in a submission.

This must be called before the command encoder(s) provided to
[`StagingBelt::write_buffer()`] are submitted.

At this point, all the partially used staging buffers are closed (cannot be used for
further writes) until after [`StagingBelt::recall()`] is called *and* the GPU is done
copying the data from them.

```rust
fn finish(self: & mut Self)
```



## wgpu::util::belt::StagingBelt::finish_and_recall_on_submit

*Function*

Convenience for [`StagingBelt::finish()`] followed by a deferred
[`StagingBelt::recall()`] that runs automatically when `encoder`'s command
buffer is submitted.

After calling this method, the staging belt's internal buffers will be
re-mapped for write once the submission completes, without requiring an
explicit call to [`StagingBelt::recall()`].

Like [`StagingBelt::recall()`], this method does not block.

# Important

`encoder` must be finished (via [`CommandEncoder::finish()`]) and the
resulting [`CommandBuffer`] must be submitted to the [`Queue`] **before**
the next call that needs free staging-belt chunks. If the encoder is
never submitted, the belt's closed chunks will not be returned and the
belt will allocate new buffers indefinitely.

[`CommandBuffer`]: crate::CommandBuffer
[`Queue`]: crate::Queue

```rust
fn finish_and_recall_on_submit(self: & mut Self, encoder: &CommandEncoder)
```



## wgpu::util::belt::StagingBelt::new

*Function*

Create a new staging belt.

The `chunk_size` is the unit of internal buffer allocation; writes will be
sub-allocated within each chunk. Therefore, for optimal use of memory, the
chunk size should be:

* larger than the largest single [`StagingBelt::write_buffer()`] operation;
* 1-4 times less than the total amount of data uploaded per submission
  (per [`StagingBelt::finish()`]); and
* bigger is better, within these bounds.

The buffers returned by this [`StagingBelt`] will be have the buffer usages
[`COPY_SRC | MAP_WRITE`](crate::BufferUsages)

```rust
fn new(device: Device, chunk_size: BufferAddress) -> Self
```



## wgpu::util::belt::StagingBelt::recall

*Function*

Recall all of the closed buffers back to be reused.

This must only be called after the command encoder(s) provided to
[`StagingBelt::write_buffer()`] are submitted. Additional calls are harmless.
Not calling this as soon as possible may result in increased buffer memory usage.

```rust
fn recall(self: & mut Self)
```



## wgpu::util::belt::StagingBelt::write_buffer

*Function*

Allocate a staging belt slice of `size` to be copied into the `target` buffer
at the specified offset.

`offset` and `size` must be multiples of [`COPY_BUFFER_ALIGNMENT`]
(as is required by the underlying buffer operations).

The upload will be placed into the provided command encoder. This encoder
must be submitted after [`StagingBelt::finish()`] is called and before
[`StagingBelt::recall()`] is called.

If the `size` is greater than the size of any free internal buffer, a new buffer
will be allocated for it. Therefore, the `chunk_size` passed to [`StagingBelt::new()`]
should ideally be larger than every such size.

```rust
fn write_buffer(self: & mut Self, encoder: & mut CommandEncoder, target: &Buffer, offset: BufferAddress, size: BufferSize) -> BufferViewMut
```



