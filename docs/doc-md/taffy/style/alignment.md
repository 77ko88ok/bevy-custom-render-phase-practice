**taffy > style > alignment**

# Module: style::alignment

## Contents

**Structs**

- [`AlignContent`](#aligncontent) - Sets the distribution of space between and around content items.
- [`AlignItems`](#alignitems) - Used to control how child nodes are aligned.

**Enums**

- [`AlignContentKeyword`](#aligncontentkeyword) - The position-keyword half of [`AlignContent`] (and its alias `JustifyContent`).
- [`AlignItemsKeyword`](#alignitemskeyword) - The position-keyword half of [`AlignItems`] (and its aliases `AlignSelf`,
- [`AlignmentSafety`](#alignmentsafety) - The overflow-position modifier per [CSS Box Alignment §4.3][css-align-overflow].

**Type Aliases**

- [`AlignSelf`](#alignself) - Controls alignment of an individual node.
- [`JustifyContent`](#justifycontent) - Sets the distribution of space between and around content items.
- [`JustifyItems`](#justifyitems) - Used to control how child nodes are aligned.
- [`JustifySelf`](#justifyself) - Controls alignment of an individual node.

---

## taffy::style::alignment::AlignContent

*Struct*

Sets the distribution of space between and around content items.
For Flexbox it controls alignment in the cross axis.
For Grid it controls alignment in the block axis.

[MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/align-content)

**Fields:**
- `keyword: AlignContentKeyword` - Position keyword.
- `safety: AlignmentSafety` - Overflow-position modifier (`safe` / `unsafe`).

**Methods:**

- `fn is_safe(self: Self) -> bool` - Returns `true` iff this carries the `safe` overflow-position modifier.
- `fn keyword(self: Self) -> AlignContentKeyword` - Returns the underlying position keyword, discarding the safety modifier.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::alignment::AlignContentKeyword

*Enum*

The position-keyword half of [`AlignContent`] (and its alias `JustifyContent`).

Compute paths match on this enum directly so every match is exhaustive and
requires no `Safe*` siblings.

**Variants:**
- `Start` - Items are packed toward the start of the axis.
- `End` - Items are packed toward the end of the axis.
- `FlexStart` - Items are packed towards the flex-relative start of the axis.
- `FlexEnd` - Items are packed towards the flex-relative end of the axis.
- `Center` - Items are centered around the middle of the axis.
- `Stretch` - Items are stretched to fill the container.
- `SpaceBetween` - The first and last items are aligned flush with the edges of the container
- `SpaceEvenly` - The gap between the first and last items is exactly THE SAME as the gap
- `SpaceAround` - The gap between the first and last items is exactly HALF the gap between

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::alignment::AlignItems

*Struct*

Used to control how child nodes are aligned.
For Flexbox it controls alignment in the cross axis.
For Grid it controls alignment in the block axis.

[MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/align-items)

**Fields:**
- `keyword: AlignItemsKeyword` - Position keyword.
- `safety: AlignmentSafety` - Overflow-position modifier (`safe` / `unsafe`).

**Methods:**

- `fn is_safe(self: Self) -> bool` - Returns `true` iff this carries the `safe` overflow-position modifier.
- `fn keyword(self: Self) -> AlignItemsKeyword` - Returns the underlying position keyword, discarding the safety modifier.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::alignment::AlignItemsKeyword

*Enum*

The position-keyword half of [`AlignItems`] (and its aliases `AlignSelf`,
`JustifyItems`, `JustifySelf`).

Compute paths match on this enum directly so every match is exhaustive and
requires no `Safe*` siblings.

**Variants:**
- `Start` - Items are packed toward the start of the axis.
- `End` - Items are packed toward the end of the axis.
- `FlexStart` - Items are packed towards the flex-relative start of the axis.
- `FlexEnd` - Items are packed towards the flex-relative end of the axis.
- `SelfStart` - Items are packed toward the start of the axis as determined by the item's own
- `SelfEnd` - Items are packed toward the end of the axis as determined by the item's own
- `Center` - Items are packed along the center of the cross axis.
- `Baseline` - Items are aligned such as their baselines align.
- `Stretch` - Stretch to fill the container.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::style::alignment::AlignSelf

*Type Alias*: `AlignItems`

Controls alignment of an individual node.

Overrides the parent Node's `AlignItems` property.
For Flexbox it controls alignment in the cross axis.
For Grid it controls alignment in the block axis.

[MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/align-self)



## taffy::style::alignment::AlignmentSafety

*Enum*

The overflow-position modifier per [CSS Box Alignment §4.3][css-align-overflow].

`Safe` falls back to start-edge alignment when the alignment subject would
overflow the alignment container, so the start of the content stays visible.
`Unsafe` (the default) keeps the requested alignment even when that causes
overflow at the start edge.

CSS only defines `safe` / `unsafe` against the position values `start`, `end`,
`flex-start`, `flex-end`, `center`. The struct shape does not enforce that
constraint at the type level — the parser rejects invalid combinations, and
the compute pass treats `Safe` paired with a non-position keyword (`Stretch`,
`Baseline`, `Space*`) the same as `Unsafe`.

[css-align-overflow]: https://www.w3.org/TR/css-align-3/#overflow-values

**Variants:**
- `Unsafe` - Default — keeps the requested alignment even when the subject overflows the
- `Safe` - Falls back to the start edge when the subject would overflow, to avoid data

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## taffy::style::alignment::JustifyContent

*Type Alias*: `AlignContent`

Sets the distribution of space between and around content items.
For Flexbox it controls alignment in the main axis.
For Grid it controls alignment in the inline axis.

[MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/justify-content)



## taffy::style::alignment::JustifyItems

*Type Alias*: `AlignItems`

Used to control how child nodes are aligned.
Does not apply to Flexbox, and will be ignored if specified on a flex container.
For Grid it controls alignment in the inline axis.

[MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/justify-items)



## taffy::style::alignment::JustifySelf

*Type Alias*: `AlignItems`

Controls alignment of an individual node.

Overrides the parent Node's `JustifyItems` property.
Does not apply to Flexbox, and will be ignored if specified on a flex child.
For Grid it controls alignment in the inline axis.

[MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/justify-self)



