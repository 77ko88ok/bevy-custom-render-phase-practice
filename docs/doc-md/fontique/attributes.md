**fontique > attributes**

# Module: attributes

## Contents

**Structs**

- [`Attributes`](#attributes) - Primary attributes for font matching: [`FontWidth`], [`FontStyle`] and [`FontWeight`].

---

## fontique::attributes::Attributes

*Struct*

Primary attributes for font matching: [`FontWidth`], [`FontStyle`] and [`FontWeight`].

These are used to [configure] a [`Query`].

[configure]: crate::Query::set_attributes
[`Query`]: crate::Query

**Fields:**
- `width: parlance::FontWidth`
- `style: parlance::FontStyle`
- `weight: parlance::FontWeight`

**Methods:**

- `fn new(width: FontWidth, style: FontStyle, weight: FontWeight) -> Self` - Creates new attributes from the given width, style and weight.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`



