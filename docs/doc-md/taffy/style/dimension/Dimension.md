**taffy > style > dimension > Dimension**

# Module: style::dimension::Dimension

## Contents

**Functions**

- [`auto`](#auto) - The dimension should be automatically computed according to algorithm-specific rules
- [`content`](#content) - The size should be an automatic size based on the box's content
- [`expand`](#expand) - Expand the compact representation into an [`ExpandedDimension`] enum.
- [`fit_content`](#fit_content) - The size should be computed according to the "fit content" formula:
- [`fit_content_percent`](#fit_content_percent) - The size should be computed according to the "fit content" formula:
- [`fit_content_px`](#fit_content_px) - The size should be computed according to the "fit content" formula:
- [`length`](#length) - An absolute length in some abstract units. Users of Taffy may define what they correspond
- [`max_content`](#max_content) - The size should be the "max-content" size.
- [`min_content`](#min_content) - The size should be the "min-content" size.
- [`percent`](#percent) - A percentage length relative to the size of the containing block.
- [`stretch`](#stretch) - The size should be the "stretch-fit" size: the size the box would take

---

## taffy::style::dimension::Dimension::auto

*Function*

The dimension should be automatically computed according to algorithm-specific rules
regarding the default size of boxes.

```rust
fn auto() -> Self
```



## taffy::style::dimension::Dimension::content

*Function*

The size should be an automatic size based on the box's content
(<https://www.w3.org/TR/css-flexbox-1/#valdef-flex-basis-content>)

This keyword is only valid for `flex-basis`. In any other context it behaves as [`auto`](Self::auto).

```rust
fn content() -> Self
```



## taffy::style::dimension::Dimension::expand

*Function*

Expand the compact representation into an [`ExpandedDimension`] enum.

This is useful when integrating with other libraries (e.g. for style inspection or
serialization) as it allows the value to be pattern-matched without having to work
with the raw [`CompactLength`] tagged-pointer representation directly.

```rust
fn expand(self: Self) -> ExpandedDimension
```



## taffy::style::dimension::Dimension::fit_content

*Function*

The size should be computed according to the "fit content" formula:
   `max(min_content, min(max_content, stretch))`
where `stretch` is the size the box would take if it filled the available space

```rust
fn fit_content() -> Self
```



## taffy::style::dimension::Dimension::fit_content_percent

*Function*

The size should be computed according to the "fit content" formula:
   `max(min_content, min(max_content, limit))`
where `limit` is a PERCENTAGE value

```rust
fn fit_content_percent(limit: f32) -> Self
```



## taffy::style::dimension::Dimension::fit_content_px

*Function*

The size should be computed according to the "fit content" formula:
   `max(min_content, min(max_content, limit))`
where `limit` is a LENGTH value

```rust
fn fit_content_px(limit: f32) -> Self
```



## taffy::style::dimension::Dimension::length

*Function*

An absolute length in some abstract units. Users of Taffy may define what they correspond
to in their application (pixels, logical pixels, mm, etc) as they see fit.

```rust
fn length(val: f32) -> Self
```



## taffy::style::dimension::Dimension::max_content

*Function*

The size should be the "max-content" size.
This is the smallest size that can fit the item's contents with NO soft line-wrapping opportunities taken

```rust
fn max_content() -> Self
```



## taffy::style::dimension::Dimension::min_content

*Function*

The size should be the "min-content" size.
This is the smallest size that can fit the item's contents with ALL soft line-wrapping opportunities taken

```rust
fn min_content() -> Self
```



## taffy::style::dimension::Dimension::percent

*Function*

A percentage length relative to the size of the containing block.

**NOTE: percentages are represented as a f32 value in the range [0.0, 1.0] NOT the range [0.0, 100.0]**

```rust
fn percent(val: f32) -> Self
```



## taffy::style::dimension::Dimension::stretch

*Function*

The size should be the "stretch-fit" size: the size the box would take
if it filled the available space
(<https://www.w3.org/TR/css-sizing-4/#stretch-fit-sizing>)

```rust
fn stretch() -> Self
```



