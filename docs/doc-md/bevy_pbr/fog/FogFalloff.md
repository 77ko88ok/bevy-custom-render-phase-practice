**bevy_pbr > fog > FogFalloff**

# Module: fog::FogFalloff

## Contents

**Functions**

- [`from_visibility`](#from_visibility) - Creates a [`FogFalloff::Exponential`] value from the given visibility distance in world units,
- [`from_visibility_color`](#from_visibility_color) - Creates a [`FogFalloff::Atmospheric`] value from the given visibility distance in world units,
- [`from_visibility_colors`](#from_visibility_colors) - Creates a [`FogFalloff::Atmospheric`] value from the given visibility distance in world units,
- [`from_visibility_contrast`](#from_visibility_contrast) - Creates a [`FogFalloff::Exponential`] value from the given visibility distance in world units,
- [`from_visibility_contrast_color`](#from_visibility_contrast_color) - Creates a [`FogFalloff::Atmospheric`] value from the given visibility distance in world units,
- [`from_visibility_contrast_colors`](#from_visibility_contrast_colors) - Creates a [`FogFalloff::Atmospheric`] value from the given visibility distance in world units,
- [`from_visibility_contrast_squared`](#from_visibility_contrast_squared) - Creates a [`FogFalloff::ExponentialSquared`] value from the given visibility distance in world units,
- [`from_visibility_squared`](#from_visibility_squared) - Creates a [`FogFalloff::ExponentialSquared`] value from the given visibility distance in world units,

---

## bevy_pbr::fog::FogFalloff::from_visibility

*Function*

Creates a [`FogFalloff::Exponential`] value from the given visibility distance in world units,
using the revised Koschmieder contrast threshold, [`FogFalloff::REVISED_KOSCHMIEDER_CONTRAST_THRESHOLD`].

```rust
fn from_visibility(visibility: f32) -> FogFalloff
```



## bevy_pbr::fog::FogFalloff::from_visibility_color

*Function*

Creates a [`FogFalloff::Atmospheric`] value from the given visibility distance in world units,
and a shared color for both extinction and inscattering, using the revised Koschmieder contrast threshold,
[`FogFalloff::REVISED_KOSCHMIEDER_CONTRAST_THRESHOLD`].

```rust
fn from_visibility_color(visibility: f32, extinction_inscattering_color: Color) -> FogFalloff
```



## bevy_pbr::fog::FogFalloff::from_visibility_colors

*Function*

Creates a [`FogFalloff::Atmospheric`] value from the given visibility distance in world units,
extinction and inscattering colors, using the revised Koschmieder contrast threshold,
[`FogFalloff::REVISED_KOSCHMIEDER_CONTRAST_THRESHOLD`].

## Tips
- Alpha values of the provided colors can modulate the `extinction` and `inscattering` effects;
- Using an `extinction_color` of [`Color::WHITE`] or [`Color::NONE`] disables the extinction effect;
- Using an `inscattering_color` of [`Color::BLACK`] or [`Color::NONE`] disables the inscattering effect.

```rust
fn from_visibility_colors(visibility: f32, extinction_color: Color, inscattering_color: Color) -> FogFalloff
```



## bevy_pbr::fog::FogFalloff::from_visibility_contrast

*Function*

Creates a [`FogFalloff::Exponential`] value from the given visibility distance in world units,
and a given contrast threshold in the range of `0.0` to `1.0`.

```rust
fn from_visibility_contrast(visibility: f32, contrast_threshold: f32) -> FogFalloff
```



## bevy_pbr::fog::FogFalloff::from_visibility_contrast_color

*Function*

Creates a [`FogFalloff::Atmospheric`] value from the given visibility distance in world units,
a contrast threshold in the range of `0.0` to `1.0`, and a shared color for both extinction and inscattering.

```rust
fn from_visibility_contrast_color(visibility: f32, contrast_threshold: f32, extinction_inscattering_color: Color) -> FogFalloff
```



## bevy_pbr::fog::FogFalloff::from_visibility_contrast_colors

*Function*

Creates a [`FogFalloff::Atmospheric`] value from the given visibility distance in world units,
a contrast threshold in the range of `0.0` to `1.0`, extinction and inscattering colors.

## Tips
- Alpha values of the provided colors can modulate the `extinction` and `inscattering` effects;
- Using an `extinction_color` of [`Color::WHITE`] or [`Color::NONE`] disables the extinction effect;
- Using an `inscattering_color` of [`Color::BLACK`] or [`Color::NONE`] disables the inscattering effect.

```rust
fn from_visibility_contrast_colors(visibility: f32, contrast_threshold: f32, extinction_color: Color, inscattering_color: Color) -> FogFalloff
```



## bevy_pbr::fog::FogFalloff::from_visibility_contrast_squared

*Function*

Creates a [`FogFalloff::ExponentialSquared`] value from the given visibility distance in world units,
and a given contrast threshold in the range of `0.0` to `1.0`.

```rust
fn from_visibility_contrast_squared(visibility: f32, contrast_threshold: f32) -> FogFalloff
```



## bevy_pbr::fog::FogFalloff::from_visibility_squared

*Function*

Creates a [`FogFalloff::ExponentialSquared`] value from the given visibility distance in world units,
using the revised Koschmieder contrast threshold, [`FogFalloff::REVISED_KOSCHMIEDER_CONTRAST_THRESHOLD`].

```rust
fn from_visibility_squared(visibility: f32) -> FogFalloff
```



