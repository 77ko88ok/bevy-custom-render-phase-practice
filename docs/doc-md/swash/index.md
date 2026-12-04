# swash

Font introspection, complex text shaping and glyph rendering.

For a comprehensive list of features provided by this crate, please check out
the [readme](https://github.com/dfrg/swash/blob/main/README.md) on GitHub.

# Note

This is a low level library focusing on implementations of OpenType and
various related Unicode specifications for building high quality, high performance
text layout and rendering components with minimal overhead.

If you're looking for something higher level, please stay tuned-- work is in
progress.

# Usage

The primary currency in this crate is the [`FontRef`] struct so you'll want to
start there to learn how to construct and use fonts.

Documentation for [shaping](shape) and [scaling](scale) is provided in
the respective modules.

## Modules

### [`swash`](swash.md)

*2 type aliases, 5 modules*

### [`attributes`](attributes.md)

*1 enum, 5 structs*

### [`attributes::Attributes`](attributes/Attributes.md)

*1 function*

### [`cache`](cache.md)

*1 struct*

### [`charmap`](charmap.md)

*2 structs*

### [`feature`](feature.md)

*1 enum, 4 structs*

### [`font`](font.md)

*1 trait, 3 structs*

### [`font::FontRef`](font/FontRef.md)

*1 function*

### [`internal::fixed`](internal/fixed.md)

*1 struct*

### [`metrics`](metrics.md)

*3 structs*

### [`palette`](palette.md)

*1 enum, 2 structs*

### [`scale`](scale.md)

*2 enums, 2 modules, 2 type aliases, 4 structs*

### [`scale::Render`](scale/Render.md)

*3 functions*

### [`scale::ScaleContext`](scale/ScaleContext.md)

*1 function*

### [`scale::Scaler`](scale/Scaler.md)

*6 functions*

### [`scale::ScalerBuilder`](scale/ScalerBuilder.md)

*2 functions*

### [`scale::image`](scale/image.md)

*1 enum, 1 struct*

### [`scale::outline`](scale/outline.md)

*3 structs*

### [`setting`](setting.md)

*1 struct*

### [`shape`](shape.md)

*1 enum, 1 module, 3 structs*

### [`shape::ShapeContext`](shape/ShapeContext.md)

*1 function*

### [`shape::Shaper`](shape/Shaper.md)

*3 functions*

### [`shape::ShaperBuilder`](shape/ShaperBuilder.md)

*2 functions*

### [`shape::cluster`](shape/cluster.md)

*3 structs*

### [`strike`](strike.md)

*3 structs*

### [`string`](string.md)

*1 enum, 3 structs*

### [`tag`](tag.md)

*1 type alias, 2 functions*

### [`text`](text.md)

*1 module*

### [`text::analyze`](text/analyze.md)

*1 enum, 1 function, 1 struct*

### [`text::cluster`](text/cluster.md)

*1 enum, 1 type alias*

### [`text::cluster::char`](text/cluster/char.md)

*1 enum, 1 struct*

### [`text::cluster::cluster`](text/cluster/cluster.md)

*1 constant, 1 enum, 2 structs*

### [`text::cluster::cluster::CharCluster`](text/cluster/cluster/CharCluster.md)

*1 function*

### [`text::cluster::info`](text/cluster/info.md)

*2 enums, 2 structs*

### [`text::cluster::parse`](text/cluster/parse.md)

*1 struct*

### [`text::cluster::token`](text/cluster/token.md)

*1 struct*

### [`text::compose`](text/compose.md)

*1 struct*

### [`text::lang`](text/lang.md)

*1 enum, 1 struct*

### [`text::unicode`](text/unicode.md)

*1 enum, 1 struct, 1 trait*

### [`text::unicode_data`](text/unicode_data.md)

*1 constant, 8 enums*

### [`variation`](variation.md)

*5 structs*

### [`variation::Variation`](variation/Variation.md)

*1 function*

