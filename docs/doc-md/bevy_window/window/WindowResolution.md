**bevy_window > window > WindowResolution**

# Module: window::WindowResolution

## Contents

**Functions**

- [`base_scale_factor`](#base_scale_factor) - The window scale factor as reported by the window backend.
- [`scale_factor`](#scale_factor) - The ratio of physical pixels to logical pixels.
- [`scale_factor_override`](#scale_factor_override) - The scale factor set with [`WindowResolution::set_scale_factor_override`].
- [`set`](#set) - Set the window's logical resolution.
- [`set_scale_factor_override`](#set_scale_factor_override) - Set the window's scale factor, this will be used over what the backend decides.
- [`with_scale_factor_override`](#with_scale_factor_override) - Builder method for adding a scale factor override to the resolution.

---

## bevy_window::window::WindowResolution::base_scale_factor

*Function*

The window scale factor as reported by the window backend.

This value is unaffected by [`WindowResolution::scale_factor_override`].

```rust
fn base_scale_factor(self: &Self) -> f32
```



## bevy_window::window::WindowResolution::scale_factor

*Function*

The ratio of physical pixels to logical pixels.

`physical_pixels = logical_pixels * scale_factor`

```rust
fn scale_factor(self: &Self) -> f32
```



## bevy_window::window::WindowResolution::scale_factor_override

*Function*

The scale factor set with [`WindowResolution::set_scale_factor_override`].

This value may be different from the scale factor reported by the window backend.

```rust
fn scale_factor_override(self: &Self) -> Option<f32>
```



## bevy_window::window::WindowResolution::set

*Function*

Set the window's logical resolution.

```rust
fn set(self: & mut Self, width: f32, height: f32)
```



## bevy_window::window::WindowResolution::set_scale_factor_override

*Function*

Set the window's scale factor, this will be used over what the backend decides.

This can change the logical and physical sizes if the resulting physical
size is not within the limits.

```rust
fn set_scale_factor_override(self: & mut Self, scale_factor_override: Option<f32>)
```



## bevy_window::window::WindowResolution::with_scale_factor_override

*Function*

Builder method for adding a scale factor override to the resolution.

```rust
fn with_scale_factor_override(self: Self, scale_factor_override: f32) -> Self
```



