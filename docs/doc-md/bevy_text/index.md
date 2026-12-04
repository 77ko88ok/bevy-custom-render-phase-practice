# bevy_text

This crate provides the tools for positioning and rendering text in Bevy.

# `Font`

Fonts contain information for drawing glyphs, which are shapes that typically represent a single character,
but in some cases part of a "character" (grapheme clusters) or more than one character (ligatures).

A font *face* is part of a font family,
and is distinguished by its style (e.g. italic), its weight (e.g. bold) and its stretch (e.g. condensed).

In Bevy, [`Font`]s are loaded by the [`FontLoader`] as [assets](bevy_asset::AssetPlugin).

# `TextPipeline`

The [`TextPipeline`] resource does all of the heavy lifting for rendering text.

UI `Text` is first measured by creating a [`TextMeasureInfo`] in [`TextPipeline::create_text_measure`],
which is called by the `measure_text_system` system of `bevy_ui`.

Note that text measurement is only relevant in a UI context.

With the actual text bounds defined, the `bevy_ui::widget::text::text_system` system (in a UI context)
or `bevy_sprite::text2d::update_text2d_layout` system (in a 2d world space context)
passes it into [`TextPipeline::update_text_layout_info`], which:

1. updates a [`Layout`](parley::Layout) from the [`TextSpan`]s, generating new [`FontAtlas`]es if necessary.
2. iterates over each glyph in the [`Layout`](parley::Layout) to create a [`PositionedGlyph`],
   retrieving glyphs from the cache, or rasterizing to a [`FontAtlas`] if necessary.
3. [`PositionedGlyph`]s are stored in a [`TextLayoutInfo`],
   which contains all the information that downstream systems need for rendering.

## Modules

### [`bevy_text`](bevy_text.md)

*1 constant, 1 module, 3 structs*

### [`bounds`](bounds.md)

*1 struct*

### [`cursor`](cursor.md)

*1 struct*

### [`editing`](editing.md)

*1 enum, 1 function, 4 structs*

### [`editing::EditableText`](editing/EditableText.md)

*3 functions*

### [`error`](error.md)

*1 enum*

### [`font`](font.md)

*1 function, 1 struct*

### [`font_atlas`](font_atlas.md)

*2 structs, 3 functions*

### [`font_atlas_set`](font_atlas_set.md)

*2 structs*

### [`font_loader`](font_loader.md)

*1 enum, 1 struct*

### [`glyph`](glyph.md)

*3 structs*

### [`inline_box`](inline_box.md)

*1 enum, 1 struct*

### [`parley_context`](parley_context.md)

*4 structs*

### [`parley_context::FontCx`](parley_context/FontCx.md)

*1 function*

### [`pipeline`](pipeline.md)

*1 enum, 4 structs*

### [`pipeline::TextPipeline`](pipeline/TextPipeline.md)

*2 functions*

### [`scroll`](scroll.md)

*1 function, 2 structs*

### [`text`](text.md)

*1 constant, 1 function, 11 enums, 22 structs*

### [`text::ComputedTextBlock`](text/ComputedTextBlock.md)

*1 function*

### [`text::FontFeaturesBuilder`](text/FontFeaturesBuilder.md)

*2 functions*

### [`text_access`](text_access.md)

*1 trait, 4 structs*

### [`text_access::TextReader`](text_access/TextReader.md)

*1 function*

### [`text_edit`](text_edit.md)

*1 enum, 1 function, 1 struct*

### [`text_edit::TextEdit`](text_edit/TextEdit.md)

*1 function*

