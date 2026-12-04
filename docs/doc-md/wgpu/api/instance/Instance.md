**wgpu > api > instance > Instance**

# Module: api::instance::Instance

## Contents

**Functions**

- [`create_surface`](#create_surface) - Creates a new surface targeting a given window/canvas/surface/etc..
- [`create_surface_unsafe`](#create_surface_unsafe) - Creates a new surface targeting a given window/canvas/surface/etc. using an unsafe target.
- [`enabled_backend_features`](#enabled_backend_features) - Returns which backends can be picked for the current build configuration.
- [`new`](#new) - Create an new instance of wgpu using the given options and enabled backends.
- [`poll_all`](#poll_all) - Polls all devices.
- [`request_adapter`](#request_adapter) - Retrieves an [`Adapter`] which matches the given [`RequestAdapterOptions`].

---

## wgpu::api::instance::Instance::create_surface

*Function*

Creates a new surface targeting a given window/canvas/surface/etc..

Internally, this creates surfaces for all backends that are enabled for this instance.

See [`SurfaceTarget`] for what targets are supported.
See [`Instance::create_surface_unsafe()`] for surface creation with unsafe target variants.

Most commonly used are window handles (or provider of windows handles)
which can be passed directly as they're automatically converted to [`SurfaceTarget`].

```rust
fn create_surface<'window, impl Into<SurfaceTarget<'window>>>(self: &Self, target: impl Trait) -> Result<Surface<'window>, CreateSurfaceError>
```



## wgpu::api::instance::Instance::create_surface_unsafe

*Function*

Creates a new surface targeting a given window/canvas/surface/etc. using an unsafe target.

Internally, this creates surfaces for all backends that are enabled for this instance.

See [`SurfaceTargetUnsafe`] for what targets are supported.
See [`Instance::create_surface`] for surface creation with safe target variants.

# Safety

- See respective [`SurfaceTargetUnsafe`] variants for safety requirements.

```rust
fn create_surface_unsafe<'window>(self: &Self, target: SurfaceTargetUnsafe) -> Result<Surface<'window>, CreateSurfaceError>
```



## wgpu::api::instance::Instance::enabled_backend_features

*Function*

Returns which backends can be picked for the current build configuration.

The returned set depends on a combination of target platform and enabled features.
This does *not* do any runtime checks and is exclusively based on compile time information.

`InstanceDescriptor::backends` does not need to be a subset of this,
but any backend that is not in this set, will not be picked.

```rust
fn enabled_backend_features() -> Backends
```



## wgpu::api::instance::Instance::new

*Function*

Create an new instance of wgpu using the given options and enabled backends.

# Panics

- If no backend feature for the active target platform is enabled,
  this method will panic; see [`Instance::enabled_backend_features()`].

```rust
fn new(desc: InstanceDescriptor) -> Self
```



## wgpu::api::instance::Instance::poll_all

*Function*

Polls all devices.

If `force_wait` is true and this is not running on the web, then this
function will block until all in-flight buffers have been mapped and
all submitted commands have finished execution.

Return `true` if all devices' queues are empty, or `false` if there are
queue submissions still in flight. (Note that, unless access to all
[`Queue`s] associated with this [`Instance`] is coordinated somehow,
this information could be out of date by the time the caller receives
it. `Queue`s can be shared between threads, and other threads could
submit new work at any time.)

On the web, this is a no-op. `Device`s are automatically polled.

[`Queue`s]: Queue

```rust
fn poll_all(self: &Self, force_wait: bool) -> bool
```



## wgpu::api::instance::Instance::request_adapter

*Function*

Retrieves an [`Adapter`] which matches the given [`RequestAdapterOptions`].

Some options are "soft", so treated as non-mandatory. Others are "hard".

If no adapters are found that satisfy all the "hard" options, an error is returned.

When targeting WebGL2, a [`compatible_surface`](RequestAdapterOptions::compatible_surface)
must be specified; using `RequestAdapterOptions::default()` will not succeed.

```rust
fn request_adapter(self: &Self, options: &RequestAdapterOptions) -> impl Trait
```



