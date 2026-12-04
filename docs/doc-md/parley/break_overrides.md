**parley > break_overrides**

# Module: break_overrides

## Contents

**Structs**

- [`AsciiLineBreakTable`](#asciilinebreaktable) - A line break override table for ASCII character pairs.
- [`AsciiLineBreakTableBuilder`](#asciilinebreaktablebuilder) - A builder for an [`AsciiLineBreakTable`].
- [`LineBreakContext`](#linebreakcontext) - Context for a potential line break opportunity between two adjacent code points.

**Statics**

- [`CHROMIUM_LINE_BREAK_OVERRIDE`](#chromium_line_break_override) - A line break override function mirroring Chromium's preferred line breaking behavior.

**Type Aliases**

- [`LineBreakOverrideFn`](#linebreakoverridefn) - Line break opportunity override.

---

## parley::break_overrides::AsciiLineBreakTable

*Struct*

A line break override table for ASCII character pairs.

See [`LineBreakOverrideFn`] for more details.

All table operations are `const`, which means that derived tables don't
need a runtime construction step.

The table is row-deduplicated. Each `before` character maps to
one of `N` distinct rows, so tables can be kept tiny.

# Example

```
# use parley::{CHROMIUM_LINE_BREAK_OVERRIDE, FontContext, LayoutContext};
# let mut font_cx = FontContext::default();
# let mut layout_cx: LayoutContext<[u8; 4]> = LayoutContext::new();
let text = "Hello there!";
let mut builder = layout_cx.ranged_builder(&mut font_cx, text, 1.0, true);
// Emulate Chromium:
builder.set_line_break_override(Some(CHROMIUM_LINE_BREAK_OVERRIDE));
let layout = builder.build(text);
# let _ = layout;
```

**Generic Parameters:**
- const N

**Methods:**

- `fn lookup(self: &Self, before: char, after: char) -> Option<bool>` - Look up the break override for a `(before, after)` pair.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::break_overrides::AsciiLineBreakTableBuilder

*Struct*

A builder for an [`AsciiLineBreakTable`].

Construction is `const`. We create a dense `128 x 128` grid of overrides,
then compress it into a row-deduplicated table via [`AsciiLineBreakTableBuilder::build`].

**Methods:**

- `fn new() -> Self` - A builder that defers every pair to the default ICU behavior.
- `fn with_pairs(self: Self, before: RangeInclusive<char>, after: RangeInclusive<char>, allow_break: bool) -> Self` - Override every pair in the cartesian product of the two inclusive ASCII
- `fn build<const N>(self: &Self) -> AsciiLineBreakTable<N>` - Compress the dense grid into a row-deduplicated [`AsciiLineBreakTable`]

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## parley::break_overrides::CHROMIUM_LINE_BREAK_OVERRIDE

*Static*

A line break override function mirroring Chromium's preferred line breaking behavior.

See: <https://source.chromium.org/chromium/chromium/src/+/main:third_party/blink/renderer/platform/text/character_property_data_generator.cc;l=449-495>

# Differences from other browsers

## Compared to Safari

Chromium (and this table) differs from Safari in 9 cases:
 - A "-" followed by one of "!|$|)|/|:|;|?|]|}" is suppressed in Chromium, but broken in Safari.

## Compared to Firefox

Firefox always defers to the default ICU behavior.

```rust
static CHROMIUM_LINE_BREAK_OVERRIDE: &LineBreakOverrideFn
```



## parley::break_overrides::LineBreakContext

*Struct*

Context for a potential line break opportunity between two adjacent code points.

**Fields:**
- `before_before: Option<char>` - The code point before the `before` code point, if any.
- `before: char` - The code point before the potential break.
- `after: char` - The code point after the potential break.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parley::break_overrides::LineBreakOverrideFn

*Type Alias*: `dyn Fn`

Line break opportunity override.

Called for each adjacent pair of Unicode code points in the text, in order,
with a [`LineBreakContext`] describing the potential break.

Returning:
   - `Some(true)`  : forces a line break opportunity between the pair
   - `Some(false)` : suppresses any opportunity
   - `None`        : defers to the default (ICU) behavior

Mandatory breaks are unaffected (e.g. `\n`).

This is typically used to force preferential line breaking decisions when it
comes to ASCII punctuation like `/`, `-`, etc. For example, to prevent break
opportunities within "1/2".

A separate use case is to match the line breaking behavior of existing systems
such as web browsers. See [`CHROMIUM_LINE_BREAK_OVERRIDE`] for a ready-made
override function that mirrors Chromium's behavior.



