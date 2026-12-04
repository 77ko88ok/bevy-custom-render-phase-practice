**skrifa**

# Module: skrifa

## Contents

**Modules**

- [`attribute`](#attribute) - Primary attributes typically used for font classification and selection.
- [`bitmap`](#bitmap) - Bitmap strikes and glyphs.
- [`charmap`](#charmap) - Mapping of characters (codepoints, not graphemes) to nominal glyph identifiers.
- [`color`](#color) - Drawing color glyphs.
- [`font`](#font) - Basic representation of an in-memory font resource.
- [`instance`](#instance) - Helpers for selecting a font size and location in variation space.
- [`metrics`](#metrics) - Global font and glyph specific metrics.
- [`outline`](#outline) - Loading, scaling and hinting of glyph outlines.
- [`prelude`](#prelude) - Useful collection of common types suitable for glob importing.
- [`setting`](#setting) - Definitions for specifying variations and typographic features.
- [`string`](#string) - Localized strings describing font names and other metadata.

---

## Module: attribute

Primary attributes typically used for font classification and selection.



## Module: bitmap

Bitmap strikes and glyphs.



## Module: charmap

Mapping of characters (codepoints, not graphemes) to nominal glyph identifiers.

If you have never run into character to glyph mapping before
[Glyph IDs and the 'cmap' table](https://rsheeter.github.io/font101/#glyph-ids-and-the-cmap-table)
might be informative.

The functionality in this module provides a 1-to-1 mapping from Unicode
characters (or [Unicode variation sequences](http://unicode.org/faq/vs.html)) to
nominal or "default" internal glyph identifiers for a given font.
This is a necessary first step, but generally insufficient for proper layout of
[complex text](https://en.wikipedia.org/wiki/Complex_text_layout) or even
simple text containing diacritics and ligatures.

Comprehensive mapping of characters to positioned glyphs requires a process called
shaping. For more detail, see: [Why do I need a shaping engine?](https://harfbuzz.github.io/why-do-i-need-a-shaping-engine.html)



## Module: color

Drawing color glyphs.

# Examples
## Retrieve the clip box of a COLRv1 glyph if it has one:

```
# use core::result::Result;
# use skrifa::{instance::{Size, Location}, color::{ColorGlyphFormat, ColorPainter, PaintError}, GlyphId, MetadataProvider};
# fn get_colr_bb(font: read_fonts::FontRef, color_painter_impl : &mut impl ColorPainter, glyph_id : GlyphId, size: Size) -> Result<(), PaintError> {
match font.color_glyphs()
      .get_with_format(glyph_id, ColorGlyphFormat::ColrV1)
      .expect("Glyph not found.")
      .bounding_box(&Location::default(), size)
{
  Some(bounding_box) => {
      println!("Bounding box is {:?}", bounding_box);
  }
  None => {
      println!("Glyph has no clip box.");
  }
}
# Ok(())
# }
```

## Paint a COLRv1 glyph given a font, and a glyph id and a [`ColorPainter`] implementation:
```
# use core::result::Result;
# use skrifa::{instance::{Size, Location}, color::{ColorGlyphFormat, ColorPainter, PaintError}, GlyphId, MetadataProvider};
# fn paint_colr(font: read_fonts::FontRef, color_painter_impl : &mut impl ColorPainter, glyph_id : GlyphId) -> Result<(), PaintError> {
let color_glyph = font.color_glyphs()
                    .get_with_format(glyph_id, ColorGlyphFormat::ColrV1)
                    .expect("Glyph not found");
color_glyph.paint(&Location::default(), color_painter_impl)
# }
```




## Module: font

Basic representation of an in-memory font resource.



## Module: instance

Helpers for selecting a font size and location in variation space.



## Module: metrics

Global font and glyph specific metrics.

Metrics are various measurements that define positioning and layout
characteristics for a font. They come in two flavors:

* Global metrics: these are applicable to all glyphs in a font and generally
  define values that are used for the layout of a collection of glyphs. For example,
  the ascent, descent and leading values determine the position of the baseline where
  a glyph should be rendered as well as the suggested spacing above and below it.

* Glyph metrics: these apply to single glyphs. For example, the advance
  width value describes the distance between two consecutive glyphs on a line.

### Selecting an "instance"
Both global and glyph specific metrics accept two additional pieces of information
to select the desired instance of a font:
* Size: represented by the [Size] type, this determines the scaling factor that is
  applied to all metrics.
* Normalized variation coordinates: represented by the [LocationRef] type,
  these define the position in design space for a variable font. For a non-variable
  font, these coordinates are ignored and you can pass [LocationRef::default()]
  as an argument for this parameter.




## Module: outline

Loading, scaling and hinting of glyph outlines.

This module provides support for retrieving (optionally scaled and hinted)
glyph outlines in the form of vector paths.

# Drawing a glyph

Generating SVG [path commands](https://developer.mozilla.org/en-US/docs/Web/SVG/Attribute/d#path_commands)
for a character (this assumes a local variable `font` of type [`FontRef`]):

```rust
use skrifa::{
    instance::{LocationRef, Size},
    outline::{DrawSettings, OutlinePen},
    FontRef, MetadataProvider,
};

# fn wrapper(font: FontRef) {
// First, grab the set of outline glyphs from the font.
let outlines = font.outline_glyphs();

// Find the glyph identifier for our character.
let glyph_id = font.charmap().map('Q').unwrap();

// Grab the outline glyph.
let glyph = outlines.get(glyph_id).unwrap();

// Define how we want the glyph to be drawn. This creates
// settings for an instance without hinting at a size of
// 16px with no variations applied.
let settings = DrawSettings::unhinted(Size::new(16.0), LocationRef::default());

// Alternatively, we can apply variations like so:
let var_location = font.axes().location(&[("wght", 650.0), ("wdth", 100.0)]);
let settings = DrawSettings::unhinted(Size::new(16.0), &var_location);

// At this point, we need a "sink" to receive the resulting path. This
// is done by creating an implementation of the OutlinePen trait.

// Let's make one that generates SVG path data.
#[derive(Default)]
struct SvgPath(String);

// Implement the OutlinePen trait for this type. This emits the appropriate
// SVG path commands for each element type.
impl OutlinePen for SvgPath {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push_str(&format!("M{x:.1},{y:.1} "));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.push_str(&format!("L{x:.1},{y:.1} "));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.0
            .push_str(&format!("Q{cx0:.1},{cy0:.1} {x:.1},{y:.1} "));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.push_str(&format!(
            "C{cx0:.1},{cy0:.1} {cx1:.1},{cy1:.1} {x:.1},{y:.1} "
        ));
    }

    fn close(&mut self) {
        self.0.push_str("Z ");
    }
}
// Now, construct an instance of our pen.
let mut svg_path = SvgPath::default();

// And draw the glyph!
glyph.draw(settings, &mut svg_path).unwrap();

// See what we've drawn.
println!("{}", svg_path.0);
# }
```



## Module: prelude

Useful collection of common types suitable for glob importing.



## Module: setting

Definitions for specifying variations and typographic features.



## Module: string

Localized strings describing font names and other metadata.

This provides higher level interfaces for accessing the data in the
OpenType [name](https://learn.microsoft.com/en-us/typography/opentype/spec/name)
table.

# Example
The following function will print all localized strings from the set
of predefined identifiers in a font:
```
use skrifa::{string::StringId, MetadataProvider};

fn print_well_known_strings<'a>(font: &impl MetadataProvider<'a>) {
    for id in StringId::predefined() {
        let strings = font.localized_strings(id);
        if strings.clone().next().is_some() {
            println!("[{:?}]", id);
            for string in font.localized_strings(id) {
                println!("{:?} {}", string.language(), string.to_string());
            }
        }
    }
}
```



