**bevy_gizmos > arrows**

# Module: arrows

## Contents

**Structs**

- [`ArrowBuilder`](#arrowbuilder) - A builder returned by [`GizmoBuffer::arrow`] and [`GizmoBuffer::arrow_2d`]

---

## bevy_gizmos::arrows::ArrowBuilder

*Struct*

A builder returned by [`GizmoBuffer::arrow`] and [`GizmoBuffer::arrow_2d`]

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn with_tip_length(self: Self, length: f32) -> Self` - Change the length of the tips to be `length`.
- `fn with_double_end(self: Self) -> Self` - Adds another tip to the arrow, appended in the start point.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)` - Draws the arrow, by drawing lines with the stored [`GizmoBuffer`]



