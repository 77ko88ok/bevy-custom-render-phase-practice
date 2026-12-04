**bevy_color > color_range**

# Module: color_range

## Contents

**Traits**

- [`ColorRange`](#colorrange) - Represents a range of colors that can be linearly interpolated, defined by a start and

---

## bevy_color::color_range::ColorRange

*Trait*

Represents a range of colors that can be linearly interpolated, defined by a start and
end point which must be in the same color space. It works for any color type that
implements [`Mix`].

This is useful for defining gradients or animated color transitions.

**Methods:**

- `at`: Get the color value at the given interpolation factor, which should be between 0.0 (start)



