**taffy > style_helpers**

# Module: style_helpers

## Contents

**Functions**

- [`auto`](#auto) - Returns the auto value for that type
- [`evenly_sized_tracks`](#evenly_sized_tracks) - Returns a grid template containing `count` evenly sized tracks
- [`fit_content`](#fit_content) - Returns a value of the inferred type which represent a `fit-content(…)` value
- [`flex`](#flex) - Shorthand for minmax(0, Nfr). Probably what you want if you want exactly evenly sized tracks.
- [`fr`](#fr) - Create a `Fraction` track sizing function (`fr` in CSS)
- [`length`](#length) - Returns a value of the inferred type which represent an absolute length
- [`line`](#line) - Specifies a grid line to place a grid item between in CSS Grid Line coordinates:
- [`max_content`](#max_content) - Returns the auto value for that type
- [`min_content`](#min_content) - Returns the auto value for that type
- [`minmax`](#minmax) - Returns a MinMax with min value of min and max value of max
- [`percent`](#percent) - Returns a value of the inferred type which represent a percentage
- [`repeat`](#repeat) - Returns an auto-repeated track definition
- [`span`](#span) - Returns a GridPlacement::Span
- [`zero`](#zero) - Returns the zero value for that type

**Traits**

- [`FromFr`](#fromfr) - Trait to create constant percent values from plain numbers
- [`FromLength`](#fromlength) - Trait to create absolute length values from plain numbers
- [`FromPercent`](#frompercent) - Trait to create constant percent values from plain numbers
- [`TaffyAuto`](#taffyauto) - Trait to abstract over auto values
- [`TaffyFitContent`](#taffyfitcontent) - Trait to create `fit-content(…)` values from plain numbers
- [`TaffyGridLine`](#taffygridline) - Trait to abstract over grid line values
- [`TaffyGridSpan`](#taffygridspan) - Trait to abstract over grid span values
- [`TaffyMaxContent`](#taffymaxcontent) - Trait to abstract over max_content values
- [`TaffyMinContent`](#taffymincontent) - Trait to abstract over min_content values
- [`TaffyZero`](#taffyzero) - Trait to abstract over zero values

---

## taffy::style_helpers::FromFr

*Trait*

Trait to create constant percent values from plain numbers

**Methods:**

- `from_fr`: Converts into an `Into<f64>` into Self



## taffy::style_helpers::FromLength

*Trait*

Trait to create absolute length values from plain numbers

**Methods:**

- `from_length`: Converts into an `Into<f64>` into Self



## taffy::style_helpers::FromPercent

*Trait*

Trait to create constant percent values from plain numbers

**Methods:**

- `from_percent`: Converts into an `Into<f64>` into Self



## taffy::style_helpers::TaffyAuto

*Trait*

Trait to abstract over auto values

**Methods:**

- `AUTO`: The auto value for type implementing TaffyAuto



## taffy::style_helpers::TaffyFitContent

*Trait*

Trait to create `fit-content(…)` values from plain numbers

**Methods:**

- `fit_content`: Converts a LengthPercentage into Self



## taffy::style_helpers::TaffyGridLine

*Trait*

Trait to abstract over grid line values

**Methods:**

- `from_line_index`: Converts an i16 into Self



## taffy::style_helpers::TaffyGridSpan

*Trait*

Trait to abstract over grid span values

**Methods:**

- `from_span`: Converts an u16 into Self



## taffy::style_helpers::TaffyMaxContent

*Trait*

Trait to abstract over max_content values

**Methods:**

- `MAX_CONTENT`: The max_content value for type implementing TaffyZero



## taffy::style_helpers::TaffyMinContent

*Trait*

Trait to abstract over min_content values

**Methods:**

- `MIN_CONTENT`: The min_content value for type implementing TaffyZero



## taffy::style_helpers::TaffyZero

*Trait*

Trait to abstract over zero values

**Methods:**

- `ZERO`: The zero value for type implementing TaffyZero



## taffy::style_helpers::auto

*Function*

Returns the auto value for that type

```rust
fn auto<T>() -> T
```



## taffy::style_helpers::evenly_sized_tracks

*Function*

Returns a grid template containing `count` evenly sized tracks

```rust
fn evenly_sized_tracks<S>(count: u16) -> std::vec::Vec<crate::GridTemplateComponent<S>>
```



## taffy::style_helpers::fit_content

*Function*

Returns a value of the inferred type which represent a `fit-content(…)` value
with the given argument.

```rust
fn fit_content<T>(argument: crate::style::LengthPercentage) -> T
```



## taffy::style_helpers::flex

*Function*

Shorthand for minmax(0, Nfr). Probably what you want if you want exactly evenly sized tracks.

```rust
fn flex<Input, Output>(flex_fraction: Input) -> Output
```



## taffy::style_helpers::fr

*Function*

Create a `Fraction` track sizing function (`fr` in CSS)

```rust
fn fr<Input, T>(flex: Input) -> T
```



## taffy::style_helpers::length

*Function*

Returns a value of the inferred type which represent an absolute length

```rust
fn length<Input, T>(value: Input) -> T
```



## taffy::style_helpers::line

*Function*

Specifies a grid line to place a grid item between in CSS Grid Line coordinates:
 - Positive indices count upwards from the start (top or left) of the explicit grid
 - Negative indices count downwards from the end (bottom or right) of the explicit grid
 - ZERO IS INVALID index, and will be treated as a GridPlacement::Auto.

```rust
fn line<T>(index: i16) -> T
```



## taffy::style_helpers::max_content

*Function*

Returns the auto value for that type

```rust
fn max_content<T>() -> T
```



## taffy::style_helpers::min_content

*Function*

Returns the auto value for that type

```rust
fn min_content<T>() -> T
```



## taffy::style_helpers::minmax

*Function*

Returns a MinMax with min value of min and max value of max

```rust
fn minmax<Output>(min: crate::MinTrackSizingFunction, max: crate::MaxTrackSizingFunction) -> Output
```



## taffy::style_helpers::percent

*Function*

Returns a value of the inferred type which represent a percentage

```rust
fn percent<Input, T>(percent: Input) -> T
```



## taffy::style_helpers::repeat

*Function*

Returns an auto-repeated track definition

```rust
fn repeat<Input, S>(repetition_kind: Input, tracks: std::vec::Vec<crate::TrackSizingFunction>) -> crate::GridTemplateComponent<S>
```



## taffy::style_helpers::span

*Function*

Returns a GridPlacement::Span

```rust
fn span<T>(span: u16) -> T
```



## taffy::style_helpers::zero

*Function*

Returns the zero value for that type

```rust
fn zero<T>() -> T
```



