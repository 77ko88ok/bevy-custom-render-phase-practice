**bevy_render > view > ViewTarget**

# Module: view::ViewTarget

## Contents

**Functions**

- [`main_texture`](#main_texture) - The "main" unsampled texture.
- [`main_texture_view`](#main_texture_view) - The "main" unsampled texture.
- [`post_process_write`](#post_process_write) - This will start a new "post process write", which assumes that the caller

---

## bevy_render::view::ViewTarget::main_texture

*Function*

The "main" unsampled texture.

```rust
fn main_texture(self: &Self) -> &Texture
```



## bevy_render::view::ViewTarget::main_texture_view

*Function*

The "main" unsampled texture.

```rust
fn main_texture_view(self: &Self) -> &TextureView
```



## bevy_render::view::ViewTarget::post_process_write

*Function*

This will start a new "post process write", which assumes that the caller
will write the [`PostProcessWrite`]'s `source` to the `destination`.

`source` is the "current" main texture. This will internally flip this
[`ViewTarget`]'s main texture to the `destination` texture, so the caller
_must_ ensure `source` is copied to `destination`, with or without modifications.
Failing to do so will cause the current main texture information to be lost.

```rust
fn post_process_write(self: &Self) -> PostProcessWrite
```



