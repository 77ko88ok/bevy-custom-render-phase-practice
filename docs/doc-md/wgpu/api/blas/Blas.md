**wgpu > api > blas > Blas**

# Module: api::blas::Blas

## Contents

**Functions**

- [`prepare_compaction_async`](#prepare_compaction_async) - Asynchronously prepares this BLAS for compaction. The callback is called once all builds
- [`ready_for_compaction`](#ready_for_compaction) - Checks whether this BLAS is ready for compaction. The returned value is `true` if

---

## wgpu::api::blas::Blas::prepare_compaction_async

*Function*

Asynchronously prepares this BLAS for compaction. The callback is called once all builds
using this BLAS are finished and the BLAS is compactable. This can be checked using
[`Blas::ready_for_compaction`]. Rebuilding this BLAS will reset its compacted state, and it
will need to be prepared again.

### Interaction with other functions
On native, `queue.submit(..)` and polling devices (that is calling `instance.poll_all` or
`device.poll`) with [`PollType::Poll`] may call the callback. On native, polling devices with
[`PollType::Wait`] (optionally with a submission index greater
than the last submit the BLAS was used in) will guarantee callback is called.

[`PollType::Poll`]: wgpu_types::PollType::Poll
[`PollType::Wait`]: wgpu_types::PollType::Wait

```rust
fn prepare_compaction_async<impl FnOnce(Result<(), BlasAsyncError>) + WasmNotSend + 'static>(self: &Self, callback: impl Trait)
```



## wgpu::api::blas::Blas::ready_for_compaction

*Function*

Checks whether this BLAS is ready for compaction. The returned value is `true` if
[`Blas::prepare_compaction_async`]'s callback was called with a non-error value, otherwise
this is `false`.

```rust
fn ready_for_compaction(self: &Self) -> bool
```



