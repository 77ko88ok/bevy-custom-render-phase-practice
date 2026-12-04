**taffy > style > grid > MaxTrackSizingFunction**

# Module: style::grid::MaxTrackSizingFunction

## Contents

**Functions**

- [`auto`](#auto) - The dimension should be automatically computed according to algorithm-specific rules
- [`expand`](#expand) - Expand the compact representation into an [`ExpandedMaxTrackSizingFunction`] enum.
- [`fit_content_percent`](#fit_content_percent) - The size should be computed according to the "fit content" formula:
- [`fit_content_px`](#fit_content_px) - The size should be computed according to the "fit content" formula:
- [`fr`](#fr) - The dimension as a fraction of the total available grid space (`fr` units in CSS)
- [`length`](#length) - An absolute length in some abstract units. Users of Taffy may define what they correspond
- [`max_content`](#max_content) - The size should be the "max-content" size.
- [`min_content`](#min_content) - The size should be the "min-content" size.
- [`percent`](#percent) - A percentage length relative to the size of the containing block.

---

## taffy::style::grid::MaxTrackSizingFunction::auto

*Function*

The dimension should be automatically computed according to algorithm-specific rules
regarding the default size of boxes.

```rust
fn auto() -> Self
```



## taffy::style::grid::MaxTrackSizingFunction::expand

*Function*

Expand the compact representation into an [`ExpandedMaxTrackSizingFunction`] enum.

This is useful when integrating with other libraries (e.g. for style inspection or
serialization) as it allows the value to be pattern-matched without having to work
with the raw [`CompactLength`] tagged-pointer representation directly.

```rust
fn expand(self: Self) -> ExpandedMaxTrackSizingFunction
```



## taffy::style::grid::MaxTrackSizingFunction::fit_content_percent

*Function*

The size should be computed according to the "fit content" formula:
   `max(min_content, min(max_content, limit))`
where:
   - `min_content` is the [min-content](Self::min_content) size
   - `max_content` is the [max-content](Self::max_content) size
   - `limit` is a PERCENTAGE value passed to this function

The effect of this is that the item takes the size of `limit` clamped
by the min-content and max-content sizes.

```rust
fn fit_content_percent(limit: f32) -> Self
```



## taffy::style::grid::MaxTrackSizingFunction::fit_content_px

*Function*

The size should be computed according to the "fit content" formula:
   `max(min_content, min(max_content, limit))`
where:
   - `min_content` is the [min-content](Self::min_content) size
   - `max_content` is the [max-content](Self::max_content) size
   - `limit` is a LENGTH value passed to this function

The effect of this is that the item takes the size of `limit` clamped
by the min-content and max-content sizes.

```rust
fn fit_content_px(limit: f32) -> Self
```



## taffy::style::grid::MaxTrackSizingFunction::fr

*Function*

The dimension as a fraction of the total available grid space (`fr` units in CSS)
Specified value is the numerator of the fraction. Denominator is the sum of all fraction specified in that grid dimension
Spec: <https://www.w3.org/TR/css3-grid-layout/#fr-unit>

```rust
fn fr(val: f32) -> Self
```



## taffy::style::grid::MaxTrackSizingFunction::length

*Function*

An absolute length in some abstract units. Users of Taffy may define what they correspond
to in their application (pixels, logical pixels, mm, etc) as they see fit.

```rust
fn length(val: f32) -> Self
```



## taffy::style::grid::MaxTrackSizingFunction::max_content

*Function*

The size should be the "max-content" size.
This is the smallest size that can fit the item's contents with NO soft line-wrapping opportunities taken

```rust
fn max_content() -> Self
```



## taffy::style::grid::MaxTrackSizingFunction::min_content

*Function*

The size should be the "min-content" size.
This is the smallest size that can fit the item's contents with ALL soft line-wrapping opportunities taken

```rust
fn min_content() -> Self
```



## taffy::style::grid::MaxTrackSizingFunction::percent

*Function*

A percentage length relative to the size of the containing block.

**NOTE: percentages are represented as a f32 value in the range [0.0, 1.0] NOT the range [0.0, 100.0]**

```rust
fn percent(val: f32) -> Self
```



