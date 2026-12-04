**parlance > generic_family**

# Module: generic_family

## Contents

**Enums**

- [`GenericFamily`](#genericfamily) - Generic font families, named after CSS.

---

## parlance::generic_family::GenericFamily

*Enum*

Generic font families, named after CSS.

**Variants:**
- `Serif` - Glyphs have finishing strokes, flared or tapering ends, or have actual serifed endings.
- `SansSerif` - Glyphs have stroke endings that are plain.
- `Monospace` - All glyphs have the same fixed width.
- `Cursive` - Glyphs in cursive fonts generally have either joining strokes or other
- `Fantasy` - Decorative fonts with playful representations of characters.
- `SystemUi` - Glyphs are taken from the default user interface font on a given platform.
- `UiSerif` - The default user interface serif font.
- `UiSansSerif` - The default user interface sans-serif font.
- `UiMonospace` - The default user interface monospace font.
- `UiRounded` - The default user interface font that has rounded features.
- `Emoji` - Fonts that are specifically designed to render emoji.
- `Math` - This is for the particular stylistic concerns of representing
- `FangSong` - A particular style of Chinese characters that are between serif-style

**Methods:**

- `fn parse(s: &str) -> Option<Self>` - Parses a generic family from a CSS generic family name.
- `fn all() -> &'static [Self]` - Returns a slice containing all generic family variants.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



