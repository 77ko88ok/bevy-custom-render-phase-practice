**skrifa > setting**

# Module: setting

## Contents

**Structs**

- [`Setting`](#setting) - Setting defined by a selector tag and an associated value.

**Type Aliases**

- [`VariationSetting`](#variationsetting) - Type for specifying a variation axis setting in user coordinates.

---

## skrifa::setting::Setting

*Struct*

Setting defined by a selector tag and an associated value.

This type is a generic container for properties that can be activated
or defined by a `(Tag, T)` pair where the tag selects the target
setting and the generic value of type `T` specifies the value for that
setting.

## Usage
Current usage is for specifying variation axis settings (similar to the
CSS property [font-variation-settings](https://developer.mozilla.org/en-US/docs/Web/CSS/font-variation-settings)).
See [`VariationSetting`].

In the future, this will likely also be used for specifying feature settings
(analogous to the CSS property [font-feature-settings](https://developer.mozilla.org/en-US/docs/Web/CSS/font-feature-settings))
for selecting OpenType [features](https://learn.microsoft.com/en-us/typography/opentype/spec/featuretags).

**Generic Parameters:**
- T

**Fields:**
- `selector: super::Tag` - Tag that specifies the target setting.
- `value: T` - The desired value for the setting.

**Methods:**

- `fn new(selector: Tag, value: T) -> Self` - Creates a new setting from the given selector tag and its associated

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(s: (Tag, T)) -> Self`
- **From**
  - `fn from(s: &(&str, T)) -> Self`
- **From**
  - `fn from(value: &Setting<T>) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(s: (&str, T)) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(s: &(Tag, T)) -> Self`



## skrifa::setting::VariationSetting

*Type Alias*: `Setting<f32>`

Type for specifying a variation axis setting in user coordinates.

The `selector` field should contain a tag that corresponds to a
variation axis while the `value` field specifies the desired position
on the axis in user coordinates (i.e. within the range defined by
the minimum and maximum values of the axis).

# Example
```
use skrifa::{Tag, setting::VariationSetting};

// For convenience, a conversion from (&str, f32) is provided.
let slightly_bolder: VariationSetting = ("wght", 720.0).into();

assert_eq!(slightly_bolder, VariationSetting::new(Tag::new(b"wght"), 720.0));
```



