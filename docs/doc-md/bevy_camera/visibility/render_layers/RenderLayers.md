**bevy_camera > visibility > render_layers > RenderLayers**

# Module: visibility::render_layers::RenderLayers

## Contents

**Functions**

- [`from_layers`](#from_layers) - Create a `RenderLayers` from a list of layers.
- [`none`](#none) - Create a new `RenderLayers` that belongs to no layers.
- [`with`](#with) - Add the given layer.

---

## bevy_camera::visibility::render_layers::RenderLayers::from_layers

*Function*

Create a `RenderLayers` from a list of layers.

```rust
fn from_layers(layers: &[Layer]) -> Self
```



## bevy_camera::visibility::render_layers::RenderLayers::none

*Function*

Create a new `RenderLayers` that belongs to no layers.

This is distinct from [`RenderLayers::default`], which belongs to the first layer.

```rust
fn none() -> Self
```



## bevy_camera::visibility::render_layers::RenderLayers::with

*Function*

Add the given layer.

This may be called multiple times to allow an entity to belong
to multiple rendering layers.

```rust
fn with(self: Self, layer: Layer) -> Self
```



