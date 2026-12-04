# skrifa

A robust, ergonomic, high performance crate for OpenType fonts.
  
Skrifa is a mid level library that provides access to various types
of [`metadata`](MetadataProvider) contained in a font as well as support
for loading glyph [`outlines`](outline).

It is described as "mid level" because the library is designed to sit
above low level font parsing (provided by [`read-fonts`](https://crates.io/crates/read-fonts))
and below a higher level text layout engine.

See the [readme](https://github.com/googlefonts/fontations/blob/main/skrifa/README.md)
for additional details.

## Modules

### [`skrifa`](skrifa.md)

*11 modules*

### [`attribute`](attribute.md)

*1 enum, 3 structs*

### [`attribute::Attributes`](attribute/Attributes.md)

*1 function*

### [`bitmap`](bitmap.md)

*4 enums, 4 structs*

### [`bitmap::BitmapStrikes`](bitmap/BitmapStrikes.md)

*1 function*

### [`bitmap::MaskData`](bitmap/MaskData.md)

*2 functions*

### [`charmap`](charmap.md)

*4 structs*

### [`charmap::Charmap`](charmap/Charmap.md)

*2 functions*

### [`color`](color.md)

*1 trait, 4 enums, 5 structs*

### [`color::ColorGlyph`](color/ColorGlyph.md)

*1 function*

### [`color::instance`](color/instance.md)

*1 enum, 3 structs*

### [`color::transform`](color/transform.md)

*1 type alias*

### [`glyph_name`](glyph_name.md)

*1 enum, 2 structs*

### [`glyph_name::GlyphNames`](glyph_name/GlyphNames.md)

*1 function*

### [`instance`](instance.md)

*1 type alias, 3 structs*

### [`instance::Size`](instance/Size.md)

*1 function*

### [`metrics`](metrics.md)

*1 type alias, 3 structs*

### [`outline`](outline.md)

*2 enums, 3 modules, 4 structs*

### [`outline::DrawSettings`](outline/DrawSettings.md)

*3 functions*

### [`outline::OutlineGlyph`](outline/OutlineGlyph.md)

*2 functions*

### [`outline::OutlineGlyphCollection`](outline/OutlineGlyphCollection.md)

*2 functions*

### [`outline::autohint`](outline/autohint.md)

*1 struct*

### [`outline::autohint::instance`](outline/autohint/instance.md)

*1 struct*

### [`outline::autohint::metrics`](outline/autohint/metrics.md)

*8 structs*

### [`outline::autohint::metrics::blues`](outline/autohint/metrics/blues.md)

*3 structs*

### [`outline::autohint::outline`](outline/autohint/outline.md)

*1 enum*

### [`outline::autohint::recorder`](outline/autohint/recorder.md)

*2 structs, 3 enums*

### [`outline::autohint::style`](outline/autohint/style.md)

*1 enum, 2 constants, 3 structs*

### [`outline::autohint::topo`](outline/autohint/topo.md)

*1 enum, 5 structs*

### [`outline::autohint::topo::Segment`](outline/autohint/topo/Segment.md)

*1 function*

### [`outline::error`](outline/error.md)

*1 enum*

### [`outline::glyf::hint::error`](outline/glyf/hint/error.md)

*1 enum, 1 struct*

### [`outline::glyf::hint::program`](outline/glyf/hint/program.md)

*1 enum*

### [`outline::glyf::outline`](outline/glyf/outline.md)

*1 struct*

### [`outline::hint`](outline/hint.md)

*2 structs, 3 enums*

### [`outline::path`](outline/path.md)

*1 enum*

### [`outline::pen`](outline/pen.md)

*1 enum*

### [`provider`](provider.md)

*1 trait*

### [`setting`](setting.md)

*1 struct, 1 type alias*

### [`string`](string.md)

*3 structs*

### [`variation`](variation.md)

*4 structs*

### [`variation::AxisCollection`](variation/AxisCollection.md)

*1 function*

