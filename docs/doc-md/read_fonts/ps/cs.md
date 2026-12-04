**read_fonts > ps > cs**

# Module: ps::cs

## Contents

**Structs**

- [`NopFilterSink`](#nopfiltersink) - Command sink adapter that suppresses degenerate move and line commands.
- [`TransformSink`](#transformsink) - Command sink adapter that applies a matrix and optional scale.

**Enums**

- [`CharstringKind`](#charstringkind) - The type of a PostScript charstring.

**Functions**

- [`evaluate`](#evaluate) - Evaluates the given charstring and emits the resulting commands to the

**Traits**

- [`CharstringContext`](#charstringcontext) - Trait that provides context for charstring evaluation.
- [`CommandSink`](#commandsink) - Trait for processing commands resulting from charstring evaluation.

**Constants**

- [`NESTING_DEPTH_LIMIT`](#nesting_depth_limit) - Maximum nesting depth for subroutine calls.

---

## read_fonts::ps::cs::CharstringContext

*Trait*

Trait that provides context for charstring evaluation.

**Methods:**

- `kind`: Returns the type of the charstring.
- `seac_components`: Returns the base and accent charstrings for the `seac` (standard
- `global_subr`: Returns the charstring for the global subroutine at the given index as
- `subr`: Returns the charstring for the local subroutine at the given index as
- `weight_vector`: Returns the current active weight vector for a multiple master font.



## read_fonts::ps::cs::CharstringKind

*Enum*

The type of a PostScript charstring.

**Variants:**
- `Type1` - Type1 charstring.
- `Type2` - Type2 charstring.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::cs::CommandSink

*Trait*

Trait for processing commands resulting from charstring evaluation.

During processing, the path construction operators (see "4.1 Path
Construction Operators" at <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5177.Type2.pdf#page=15>)
are simplified into the basic move, line, curve and close commands.

This also has optional callbacks for processing hint operators. See "4.3
Hint Operators" at <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5177.Type2.pdf#page=21>
for more detail.

**Methods:**

- `move_to`
- `line_to`
- `curve_to`
- `close`
- `hstem`: Horizontal stem hint at `y` with height `dy`.
- `vstem`: Vertical stem hint at `x` with width `dx`.
- `hint_mask`: Bitmask defining the hints that should be made active for the
- `counter_mask`: Bitmask defining the counter hints that should be made active for the
- `clear_hints`: Clear accumulated stem hints and all data derived from them.
- `finish`: Called when charstring evaluation is complete.



## read_fonts::ps::cs::NESTING_DEPTH_LIMIT

*Constant*: `u32`

Maximum nesting depth for subroutine calls.

See "Appendix B Type 2 Charstring Implementation Limits" at
<https://adobe-type-tools.github.io/font-tech-notes/pdfs/5177.Type2.pdf#page=33>



## read_fonts::ps::cs::NopFilterSink

*Struct*

Command sink adapter that suppresses degenerate move and line commands.

FreeType avoids emitting empty contours and zero length lines to prevent
artifacts when stem darkening is enabled. We don't support stem darkening
because it's not enabled by any of our clients but we remove the degenerate
elements regardless to match the output.

See <https://gitlab.freedesktop.org/freetype/freetype/-/blob/80a507a6b8e3d2906ad2c8ba69329bd2fb2a85ef/src/psaux/pshints.c#L1786>

**Generic Parameters:**
- 'a
- S

**Methods:**

- `fn new(inner: &'a  mut S) -> Self` - Creates a new sink that suppresses degenerate move and line commands

**Trait Implementations:**

- **CommandSink**
  - `fn hstem(self: & mut Self, y: Fixed, dy: Fixed)`
  - `fn vstem(self: & mut Self, x: Fixed, dx: Fixed)`
  - `fn hint_mask(self: & mut Self, mask: &[u8])`
  - `fn counter_mask(self: & mut Self, mask: &[u8])`
  - `fn clear_hints(self: & mut Self)`
  - `fn move_to(self: & mut Self, x: Fixed, y: Fixed)`
  - `fn line_to(self: & mut Self, x: Fixed, y: Fixed)`
  - `fn curve_to(self: & mut Self, cx1: Fixed, cy1: Fixed, cx2: Fixed, cy2: Fixed, x: Fixed, y: Fixed)`
  - `fn close(self: & mut Self)`
  - `fn finish(self: & mut Self)`



## read_fonts::ps::cs::TransformSink

*Struct*

Command sink adapter that applies a matrix and optional scale.

**Generic Parameters:**
- 'a
- S

**Methods:**

- `fn new(sink: &'a  mut S, transform: Transform) -> Self` - Creates a new sink for the given transform.
- `fn from_matrix_scale(sink: &'a  mut S, matrix: FontMatrix, scale: Option<Fixed>) -> Self` - Creates a new sink for the given matrix and optional scale.

**Trait Implementations:**

- **CommandSink**
  - `fn hstem(self: & mut Self, y: Fixed, dy: Fixed)`
  - `fn vstem(self: & mut Self, x: Fixed, dx: Fixed)`
  - `fn hint_mask(self: & mut Self, mask: &[u8])`
  - `fn counter_mask(self: & mut Self, mask: &[u8])`
  - `fn clear_hints(self: & mut Self)`
  - `fn move_to(self: & mut Self, x: Fixed, y: Fixed)`
  - `fn line_to(self: & mut Self, x: Fixed, y: Fixed)`
  - `fn curve_to(self: & mut Self, cx1: Fixed, cy1: Fixed, cx2: Fixed, cy2: Fixed, x: Fixed, y: Fixed)`
  - `fn close(self: & mut Self)`
  - `fn finish(self: & mut Self)`



## read_fonts::ps::cs::evaluate

*Function*

Evaluates the given charstring and emits the resulting commands to the
specified sink.

If the Private DICT associated with this charstring contains local
subroutines, then the `subrs` index must be provided, otherwise
`Error::MissingSubroutines` will be returned if a callsubr operator
is present.

If evaluating a CFF2 charstring and the top-level table contains an
item variation store, then `blend_state` must be provided, otherwise
`Error::MissingBlendState` will be returned if a blend operator is
present.

```rust
fn evaluate<'a, impl CharstringContext, impl CommandSink>(context: &'a impl Trait, blend_state: Option<crate::blend::BlendState<'a>>, charstring_data: &[u8], sink: &'a  mut impl Trait) -> Result<Option<crate::Fixed>, crate::error::Error>
```



