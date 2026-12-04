**parley > context**

# Module: context

## Contents

**Structs**

- [`LayoutContext`](#layoutcontext) - Shared scratch space used when constructing text layouts.

---

## parley::context::LayoutContext

*Struct*

Shared scratch space used when constructing text layouts.

This type is designed to be a global resource with only one per-application (or per-thread).

**Generic Parameters:**
- B

**Methods:**

- `fn new() -> Self`
- `fn ranged_builder<'a>(self: &'a  mut Self, fcx: &'a  mut FontContext, text: &'a str, scale: f32, quantize: bool) -> RangedBuilder<'a, B>` - Create a ranged style layout builder.
- `fn style_run_builder<'a>(self: &'a  mut Self, fcx: &'a  mut FontContext, text: &'a str, scale: f32, quantize: bool) -> StyleRunBuilder<'a, B>` - Create a builder for constructing a layout from indexed style runs.
- `fn tree_builder<'a>(self: &'a  mut Self, fcx: &'a  mut FontContext, scale: f32, quantize: bool, root_style: &TextStyle<B>) -> TreeBuilder<'a, B>` - Create a tree style layout builder.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



