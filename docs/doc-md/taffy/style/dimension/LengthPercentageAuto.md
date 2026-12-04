**taffy > style > dimension > LengthPercentageAuto**

# Module: style::dimension::LengthPercentageAuto

## Contents

**Functions**

- [`auto`](#auto) - The dimension should be automatically computed according to algorithm-specific rules
- [`expand`](#expand) - Expand the compact representation into an [`ExpandedLengthPercentageAuto`] enum.
- [`length`](#length) - An absolute length in some abstract units. Users of Taffy may define what they correspond
- [`percent`](#percent) - A percentage length relative to the size of the containing block.

---

## taffy::style::dimension::LengthPercentageAuto::auto

*Function*

The dimension should be automatically computed according to algorithm-specific rules
regarding the default size of boxes.

```rust
fn auto() -> Self
```



## taffy::style::dimension::LengthPercentageAuto::expand

*Function*

Expand the compact representation into an [`ExpandedLengthPercentageAuto`] enum.

This is useful when integrating with other libraries (e.g. for style inspection or
serialization) as it allows the value to be pattern-matched without having to work
with the raw [`CompactLength`] tagged-pointer representation directly.

```rust
fn expand(self: Self) -> ExpandedLengthPercentageAuto
```



## taffy::style::dimension::LengthPercentageAuto::length

*Function*

An absolute length in some abstract units. Users of Taffy may define what they correspond
to in their application (pixels, logical pixels, mm, etc) as they see fit.

```rust
fn length(val: f32) -> Self
```



## taffy::style::dimension::LengthPercentageAuto::percent

*Function*

A percentage length relative to the size of the containing block.

**NOTE: percentages are represented as a f32 value in the range [0.0, 1.0] NOT the range [0.0, 100.0]**

```rust
fn percent(val: f32) -> Self
```



