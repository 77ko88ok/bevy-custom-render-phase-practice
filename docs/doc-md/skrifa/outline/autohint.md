**skrifa > outline > autohint**

# Module: outline::autohint

## Contents

**Structs**

- [`HintPlan`](#hintplan) - Plan for hinting an outline.

---

## skrifa::outline::autohint::HintPlan

*Struct*

Plan for hinting an outline.

**Methods:**

- `fn new(font: &FontRef, coords: &[F2Dot14], ppem: f32, target: Target, glyph_id: GlyphId, glyph_style: GlyphStyle) -> Result<Self, DrawError>` - Creates a new hint plan.
- `fn actions(self: &Self) -> &[HintAction]` - Returns the collection of hinting actions.
- `fn horizontal_axis(self: &Self) -> Option<&Axis>` - Returns the topological analysis of the horizontal axis.
- `fn vertical_axis(self: &Self) -> Option<&Axis>` - Returns the topological analysis of the vertical axis.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



