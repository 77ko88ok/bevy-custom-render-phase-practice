**zeno > path_builder**

# Module: path_builder

## Contents

**Enums**

- [`ArcSize`](#arcsize) - Describes the size of an arc.
- [`ArcSweep`](#arcsweep) - Describes the sweep direction for an arc.

**Traits**

- [`PathBuilder`](#pathbuilder) - Trait for types that accept path commands.

---

## zeno::path_builder::ArcSize

*Enum*

Describes the size of an arc.

**Variants:**
- `Small` - An arc of <= 180 degrees will be drawn.
- `Large` - An arc of >= 180 degrees will be drawn.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zeno::path_builder::ArcSweep

*Enum*

Describes the sweep direction for an arc.

**Variants:**
- `Positive` - The arc is drawn in a positive angle direction.
- `Negative` - The arc is drawn in a negative angle direction.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zeno::path_builder::PathBuilder

*Trait*

Trait for types that accept path commands.

**Methods:**

- `current_point`: Returns the current point of the path.
- `move_to`: Moves to the specified point, beginning a new subpath.
- `rel_move_to`: Moves to the specified point, relative to the current point,
- `line_to`: Adds a line to the specified point. This will begin a new subpath
- `rel_line_to`: Adds a line to the specified point, relative to the current point. This
- `curve_to`: Adds a cubic bezier curve from the current point through the specified
- `rel_curve_to`: Adds a cubic bezier curve from the current point through the specified
- `quad_to`: Adds a quadratic bezier curve from the current point through the specified
- `rel_quad_to`: Adds a quadratic bezier curve from the current point through the specified
- `arc_to`: Adds an arc with the specified x- and y-radius, rotation angle, arc size,
- `rel_arc_to`: Adds an arc with the specified x- and y-radius, rotation angle, arc size,
- `close`: Closes the current subpath.
- `add_rect`: Adds a rectangle with the specified position and size to the path. This
- `add_round_rect`: Adds a rounded rectangle with the specified position, size and radii to
- `add_ellipse`: Adds an ellipse with the specified center and radii to the path. This
- `add_circle`: Adds a circle with the specified center and radius to the path. This



