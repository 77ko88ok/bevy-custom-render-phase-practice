**swash > scale > outline**

# Module: scale::outline

## Contents

**Structs**

- [`Layer`](#layer) - Reference to a layer in a scaled outline.
- [`LayerMut`](#layermut) - Mutable reference to a layer in a scaled outline.
- [`Outline`](#outline) - Scaled glyph outline represented as a collection of layers and a sequence

---

## swash::scale::outline::Layer

*Struct*

Reference to a layer in a scaled outline.

**Generic Parameters:**
- 'a

**Methods:**

- `fn points(self: &Self) -> &'a [Point]` - Returns the sequence of points for the layer.
- `fn verbs(self: &Self) -> &'a [Verb]` - Returns the sequence of verbs for the layer.
- `fn path(self: &Self) -> impl Trait` - Returns path data for the layer.
- `fn bounds(self: &Self) -> Bounds` - Computes the bounding box of the layer.
- `fn color_index(self: &Self) -> Option<u16>` - Returns the color index for the layer.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::scale::outline::LayerMut

*Struct*

Mutable reference to a layer in a scaled outline.

**Generic Parameters:**
- 'a

**Methods:**

- `fn points(self: &'a Self) -> &'a [Point]` - Returns the sequence of points for the layer.
- `fn points_mut(self: &'a  mut Self) -> &'a  mut [Point]` - Returns a mutable reference the sequence of points for the layer.
- `fn verbs(self: &Self) -> &'a [Verb]` - Returns the sequence of verbs for the layer.
- `fn path(self: &'a Self) -> impl Trait` - Returns path data for the layer.
- `fn bounds(self: &Self) -> Bounds` - Computes the bounding box of the layer.
- `fn color_index(self: &Self) -> Option<u16>` - Returns the color index for the layer.
- `fn transform(self: &'a  mut Self, transform: &Transform)` - Transforms this layer by the specified matrix.
- `fn embolden(self: & mut Self, x_strength: f32, y_strength: f32)` - Applies a faux bold to this layer with the specified strengths in the



## swash::scale::outline::Outline

*Struct*

Scaled glyph outline represented as a collection of layers and a sequence
of points and verbs.

**Methods:**

- `fn new() -> Self` - Creates a new empty outline.
- `fn is_color(self: &Self) -> bool` - Returns true if the outline has color layers.
- `fn len(self: &Self) -> usize` - Returns the number of layers in the outline.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no layers in the outline.
- `fn get<'a>(self: &'a Self, index: usize) -> Option<Layer<'a>>` - Returns a reference to the layer at the specified index.
- `fn get_mut<'a>(self: &'a  mut Self, index: usize) -> Option<LayerMut<'a>>` - Returns a mutable reference to the layer at the specified index.
- `fn points(self: &Self) -> &[Point]` - Returns a reference to the sequence of points in the outline.
- `fn points_mut(self: & mut Self) -> & mut [Point]` - Returns a mutable reference to the sequence of points in the outline.
- `fn verbs(self: &Self) -> &[Verb]` - Returns a reference to the sequence of verbs in the outline.
- `fn path(self: &Self) -> impl Trait` - Returns path data for the outline.
- `fn bounds(self: &Self) -> Bounds` - Computes the bounding box of the outline.
- `fn transform(self: & mut Self, transform: &Transform)` - Transforms the outline by the specified matrix.
- `fn embolden(self: & mut Self, x_strength: f32, y_strength: f32)` - Applies a faux bold to the outline with the specified strengths in the
- `fn clear(self: & mut Self)` - Clears the outline.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



