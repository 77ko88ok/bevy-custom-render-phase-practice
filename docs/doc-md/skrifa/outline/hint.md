**skrifa > outline > hint**

# Module: outline::hint

## Contents

**Structs**

- [`HintingInstance`](#hintinginstance) - Hinting instance that uses information embedded in the font to perform
- [`HintingOptions`](#hintingoptions) - Configuration settings for a hinting instance.

**Enums**

- [`Engine`](#engine) - Specifies the backend to use when applying hints.
- [`SmoothMode`](#smoothmode) - Mode selector for a smooth hinting target.
- [`Target`](#target) - Defines the target settings for hinting.

---

## skrifa::outline::hint::Engine

*Enum*

Specifies the backend to use when applying hints.

**Variants:**
- `Interpreter` - The TrueType or PostScript interpreter.
- `Auto(Option<super::GlyphStyles>)` - The automatic hinter that performs just-in-time adjustment of
- `AutoFallback` - Selects the engine based on the same rules that FreeType uses when

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::outline::hint::HintingInstance

*Struct*

Hinting instance that uses information embedded in the font to perform
grid-fitting.

**Methods:**

- `fn new<'a, impl Into<LocationRef<'a>>, impl Into<HintingOptions>>(outline_glyphs: &OutlineGlyphCollection, size: Size, location: impl Trait, options: impl Trait) -> Result<Self, DrawError>` - Creates a new embedded hinting instance for the given outline
- `fn size(self: &Self) -> Size` - Returns the currently configured size.
- `fn location(self: &Self) -> LocationRef` - Returns the currently configured normalized location in variation space.
- `fn target(self: &Self) -> Target` - Returns the currently configured hinting target.
- `fn reconfigure<'a, impl Into<LocationRef<'a>>, impl Into<HintingOptions>>(self: & mut Self, outlines: &OutlineGlyphCollection, size: Size, location: impl Trait, options: impl Trait) -> Result<(), DrawError>` - Resets the hinter state for a new font instance with the given
- `fn is_enabled(self: &Self) -> bool` - Returns true if hinting should actually be applied for this instance.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::outline::hint::HintingOptions

*Struct*

Configuration settings for a hinting instance.

**Fields:**
- `engine: Engine` - Specifies the hinting engine to use.
- `target: Target` - Defines the properties of the intended target of a hinted outline.

**Trait Implementations:**

- **From**
  - `fn from(value: Engine) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: Target) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## skrifa::outline::hint::SmoothMode

*Enum*

Mode selector for a smooth hinting target.

**Variants:**
- `Normal` - The standard smooth hinting mode.
- `Light` - Hinting with a lighter touch, typically meaning less aggressive
- `Lcd` - Hinting that is optimized for subpixel rendering with horizontal LCD
- `VerticalLcd` - Hinting that is optimized for subpixel rendering with vertical LCD

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## skrifa::outline::hint::Target

*Enum*

Defines the target settings for hinting.

**Variants:**
- `Mono` - Strong hinting style that should only be used for aliased, monochromatic
- `Smooth{ mode: SmoothMode, symmetric_rendering: bool, preserve_linear_metrics: bool }` - Hinting style that is suitable for anti-aliased rasterization.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: SmoothMode) -> Self`



