**bevy_render > diagnostic > internal > DiagnosticsRecorder**

# Module: diagnostic::internal::DiagnosticsRecorder

## Contents

**Functions**

- [`finish_frame`](#finish_frame) - Finishes recording diagnostics for the current frame.
- [`resolve`](#resolve) - Copies data from [`QuerySet`]'s to a [`Buffer`], after which it can be downloaded to CPU.

---

## bevy_render::diagnostic::internal::DiagnosticsRecorder::finish_frame

*Function*

Finishes recording diagnostics for the current frame.

The specified `callback` will be invoked when diagnostics become available.

Should be called after [`DiagnosticsRecorder::resolve`],
and **after** all commands buffers have been queued.

```rust
fn finish_frame<impl FnOnce(RenderDiagnostics) + Send + Sync + 'static>(self: & mut Self, device: &RenderDevice, callback: impl Trait)
```



## bevy_render::diagnostic::internal::DiagnosticsRecorder::resolve

*Function*

Copies data from [`QuerySet`]'s to a [`Buffer`], after which it can be downloaded to CPU.

Should be called before [`DiagnosticsRecorder::finish_frame`].

```rust
fn resolve(self: & mut Self, encoder: & mut CommandEncoder)
```



