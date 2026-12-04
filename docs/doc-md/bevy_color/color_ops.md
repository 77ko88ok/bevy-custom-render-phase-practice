**bevy_color > color_ops**

# Module: color_ops

## Contents

**Traits**

- [`Alpha`](#alpha) - Methods for manipulating alpha values.
- [`ColorToComponents`](#colortocomponents) - Trait with methods for converting colors to non-color types
- [`ColorToPacked`](#colortopacked) - Trait with methods for converting colors to packed non-color types
- [`Gray`](#gray) - Trait for returning a grayscale color of a provided lightness.
- [`Hue`](#hue) - Trait for manipulating the hue of a color.
- [`Luminance`](#luminance) - Methods for changing the luminance of a color. Note that these methods are not
- [`Mix`](#mix) - Linear interpolation of two colors within a given color space.
- [`Saturation`](#saturation) - Trait for manipulating the saturation of a color.

---

## bevy_color::color_ops::Alpha

*Trait*

Methods for manipulating alpha values.

**Methods:**

- `with_alpha`: Return a new version of this color with the given alpha value.
- `alpha`: Return the alpha component of this color.
- `set_alpha`: Sets the alpha component of this color.
- `is_fully_transparent`: Is the alpha component of this color less than or equal to 0.0?
- `is_fully_opaque`: Is the alpha component of this color greater than or equal to 1.0?



## bevy_color::color_ops::ColorToComponents

*Trait*

Trait with methods for converting colors to non-color types

**Methods:**

- `to_f32_array`: Convert to an `f32` array
- `to_f32_array_no_alpha`: Convert to an `f32` array without the alpha value
- `to_vec4`: Convert to a `Vec4`
- `to_vec3`: Convert to a `Vec3`
- `from_f32_array`: Convert from an `f32` array
- `from_f32_array_no_alpha`: Convert from an `f32` array without the alpha value
- `from_vec4`: Convert from a `Vec4`
- `from_vec3`: Convert from a `Vec3`



## bevy_color::color_ops::ColorToPacked

*Trait*

Trait with methods for converting colors to packed non-color types

**Methods:**

- `to_u8_array`: Convert to `[u8; 4]` where that makes sense (Srgba is most relevant)
- `to_u8_array_no_alpha`: Convert to `[u8; 3]` where that makes sense (Srgba is most relevant)
- `from_u8_array`: Convert from `[u8; 4]` where that makes sense (Srgba is most relevant)
- `from_u8_array_no_alpha`: Convert to `[u8; 3]` where that makes sense (Srgba is most relevant)



## bevy_color::color_ops::Gray

*Trait*

Trait for returning a grayscale color of a provided lightness.

**Methods:**

- `BLACK`: A pure black color.
- `WHITE`: A pure white color.
- `gray`: Returns a grey color with the provided lightness from (0.0 - 1.0). 0 is black, 1 is white.



## bevy_color::color_ops::Hue

*Trait*

Trait for manipulating the hue of a color.

**Methods:**

- `with_hue`: Return a new version of this color with the hue channel set to the given value.
- `hue`: Return the hue of this color [0.0, 360.0].
- `set_hue`: Sets the hue of this color.
- `rotate_hue`: Return a new version of this color with the hue channel rotated by the given degrees.



## bevy_color::color_ops::Luminance

*Trait*

Methods for changing the luminance of a color. Note that these methods are not
guaranteed to produce consistent results across color spaces,
but will be within a given space.

**Methods:**

- `luminance`: Return the luminance of this color. SDR colors are in `[0.0, 1.0]`. An HDR
- `with_luminance`: Return a new version of this color with the given luminance. The result is not
- `darker`: Return a darker version of this color. The `amount` should be between 0.0 and 1.0.
- `lighter`: Return a lighter version of this color. The `amount` should be between 0.0 and 1.0.



## bevy_color::color_ops::Mix

*Trait*

Linear interpolation of two colors within a given color space.

**Methods:**

- `mix`: Linearly interpolate between this and another color, by factor.
- `mix_assign`: Linearly interpolate between this and another color, by factor, storing the result



## bevy_color::color_ops::Saturation

*Trait*

Trait for manipulating the saturation of a color.

When working with color spaces that do not have native saturation components
the operations are performed in [`Hsla`](`crate::Hsla`).

**Methods:**

- `with_saturation`: Return a new version of this color with the saturation channel set to the given value.
- `saturation`: Return the saturation of this color [0.0, 1.0].
- `set_saturation`: Sets the saturation of this color.



