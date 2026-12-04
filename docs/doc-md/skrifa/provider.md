**skrifa > provider**

# Module: provider

## Contents

**Traits**

- [`MetadataProvider`](#metadataprovider) - Interface for types that can provide font metadata.

---

## skrifa::provider::MetadataProvider

*Trait*

Interface for types that can provide font metadata.

**Methods:**

- `attributes`: Returns the primary attributes for font classification-- stretch,
- `axes`: Returns the collection of variation axes.
- `named_instances`: Returns the collection of named variation instances.
- `localized_strings`: Returns an iterator over the collection of localized strings for the
- `glyph_names`: Returns the mapping from glyph identifiers to names.
- `metrics`: Returns the global font metrics for the specified size and location in
- `glyph_metrics`: Returns the glyph specific metrics for the specified size and location
- `charmap`: Returns the character to nominal glyph identifier mapping.
- `outline_glyphs`: Returns the collection of scalable glyph outlines.
- `color_glyphs`: Returns a collection of paintable color glyphs.
- `color_palettes`: Returns a collection of color palettes for color glyphs.
- `bitmap_strikes`: Returns a collection of bitmap strikes.



