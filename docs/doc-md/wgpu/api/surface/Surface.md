**wgpu > api > surface > Surface**

# Module: api::surface::Surface

## Contents

**Functions**

- [`configure`](#configure) - Initializes [`Surface`] for presentation.
- [`get_current_texture`](#get_current_texture) - Returns the next texture to be presented by the surface for drawing.

---

## wgpu::api::surface::Surface::configure

*Function*

Initializes [`Surface`] for presentation.

If the surface is already configured, this will wait for the GPU to come idle
before recreating the swapchain to prevent race conditions.

# Validation Errors
- Submissions that happen _during_ the configure may cause the
  internal wait-for-idle to fail, raising a validation error.

# Panics

- An old [`SurfaceTexture`] is still alive referencing an old surface.
- Texture format requested is unsupported on the surface.
- The requested color space is unsupported for the requested format
  (see [`SurfaceCapabilities::format_capabilities`]).
- `config.width` or `config.height` is zero.

```rust
fn configure(self: &Self, device: &Device, config: &SurfaceConfiguration)
```



## wgpu::api::surface::Surface::get_current_texture

*Function*

Returns the next texture to be presented by the surface for drawing.

After rendering to the returned [`SurfaceTexture`], submit work via [`Queue::submit`]
and then call [`Queue::present`] to display it.

If a [`SurfaceTexture`] referencing this surface is alive when [`Surface::configure()`]
is called, the configure call will panic.

See the documentation of [`CurrentSurfaceTexture`] for how each possible result
should be handled.

```rust
fn get_current_texture(self: &Self) -> CurrentSurfaceTexture
```



