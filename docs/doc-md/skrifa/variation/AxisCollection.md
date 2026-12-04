**skrifa > variation > AxisCollection**

# Module: variation::AxisCollection

## Contents

**Functions**

- [`location`](#location) - Given an iterator of variation settings in user space, computes an

---

## skrifa::variation::AxisCollection::location

*Function*

Given an iterator of variation settings in user space, computes an
ordered sequence of normalized coordinates.

* Setting selectors that don't match an axis are ignored.
* Setting values are clamped to the range of their associated axis
  before normalization.
* If more than one setting for an axis is provided, the last one is
  used.
* Omitted settings are set to 0.0, representing the default position
  in variation space.

# Examples

```rust
# use skrifa::prelude::*;
# fn wrapper(font: &FontRef) {
let location = font.axes().location([("wght", 250.0), ("wdth", 75.0)]);
# }
```

```rust
fn location<I>(self: &Self, settings: I) -> Location
```



