**harfrust > hb > ot_shape_plan**

# Module: hb::ot_shape_plan

## Contents

**Structs**

- [`ShapePlanKey`](#shapeplankey) - A key used for selecting a shape plan.
- [`hb_ot_shape_plan_t`](#hb_ot_shape_plan_t) - A reusable plan for shaping a text buffer.

**Traits**

- [`AnyFont`](#anyfont)

---

## harfrust::hb::ot_shape_plan::AnyFont

*Trait*

**Methods:**

- `with_font`



## harfrust::hb::ot_shape_plan::ShapePlanKey

*Struct*

A key used for selecting a shape plan.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(script: Option<Script>, direction: Direction) -> Self` - Creates a new shape plan key with the given script and direction.
- `fn language(self: Self, language: Option<&'a Language>) -> Self` - Sets the language to use for this shape plan key.
- `fn instance(self: Self, instance: Option<&ShaperInstance>) -> Self` - Sets the instance to use for this shape plan key.
- `fn features(self: Self, features: &'a [Feature]) -> Self` - Sets the features to use for this shape plan key.
- `fn matches(self: &Self, plan: &hb_ot_shape_plan_t) -> bool` - Returns true if this key is a match for the given shape plan.



## harfrust::hb::ot_shape_plan::hb_ot_shape_plan_t

*Struct*

A reusable plan for shaping a text buffer.

**Methods:**

- `fn new<impl AnyFont>(font: &impl Trait, direction: Direction, script: Option<Script>, language: Option<&Language>, user_features: &[Feature]) -> Self` - Returns a plan that can be used for shaping any buffer with the
- `fn direction(self: &Self) -> Direction` - The direction of the text.
- `fn script(self: &Self) -> Option<Script>` - The script of the text.
- `fn language(self: &Self) -> Option<&Language>` - The language of the text.



