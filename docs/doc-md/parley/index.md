# parley

Parley is a library for rich text layout.

Some key types are:
- [`FontContext`] and [`LayoutContext`] are resources which should be shared globally (or at coarse-grained boundaries).
  - [`FontContext`] is database of fonts.
  - [`LayoutContext`] is scratch space that allows for reuse of allocations between layouts.
- Builders for creating a [`Layout`]:
  - [`RangedBuilder`]: styles specified as a flat `Vec` of property spans
  - [`TreeBuilder`]: styles specified as a tree of spans
  - [`StyleRunBuilder`]: styles specified as a shared style table plus non-overlapping indexed runs

  They are constructed using [`LayoutContext::ranged_builder`], [`LayoutContext::tree_builder`],
  and [`LayoutContext::style_run_builder`].
- [`Layout`] which represents styled paragraph(s) of text and can perform shaping, line-breaking, bidi-reordering, and alignment of that text.

  `Layout` supports re-linebreaking and re-aligning many times (in case the width at which wrapping should occur changes). But if the text content or
  the styles applied to that content change then a new `Layout` must be created using a new
  `RangedBuilder`, `TreeBuilder`, or `StyleRunBuilder`.

## Usage Example

See the [examples](https://github.com/linebender/parley/tree/main/examples) directory for more complete usage examples that include rendering.

```rust
use parley::{
   Alignment, AlignmentOptions, FontContext, FontWeight, InlineBox, InlineBoxKind, Layout,
   LayoutContext, LineHeight, PositionedLayoutItem, StyleProperty,
};

// Create a FontContext (font database) and LayoutContext (scratch space).
// These are both intended to be constructed rarely (perhaps even once per app):
let mut font_cx = FontContext::new();
let mut layout_cx = LayoutContext::new();

// Create a `RangedBuilder` or a `TreeBuilder`, which are used to construct a `Layout`.
const DISPLAY_SCALE : f32 = 1.0;
const TEXT : &str = "Lorem Ipsum...";
let mut builder = layout_cx.ranged_builder(&mut font_cx, &TEXT, DISPLAY_SCALE, true);

// Set default styles that apply to the entire layout
builder.push_default(StyleProperty::FontSize(16.0));

// Set a style that applies to the first 4 characters
builder.push(StyleProperty::FontWeight(FontWeight::new(600.0)), 0..4);

// Add a box to be laid out inline with the text
builder.push_inline_box(InlineBox { id: 0, kind: InlineBoxKind::InFlow, index: 5, width: 50.0, height: 50.0 });

// Build the builder into a Layout
let mut layout: Layout<()> = builder.build(&TEXT);

// Run line-breaking and alignment on the Layout
const MAX_WIDTH : Option<f32> = Some(100.0);
layout.break_all_lines(MAX_WIDTH);
layout.align(Alignment::Start, AlignmentOptions::default());

// Inspect computed layout (see examples for more details)
let width = layout.width();
let height = layout.height();
for line in layout.lines() {
    for item in line.items() {
        match item {
            PositionedLayoutItem::GlyphRun(glyph_run) => {
                // Render the glyph run
            }
            PositionedLayoutItem::InlineBox(inline_box) => {
                // Render the inline box
            }
        };
    }
}
```

## Modules

### [`parley`](parley.md)

*1 type alias, 4 modules*

### [`break_overrides`](break_overrides.md)

*1 static, 1 type alias, 3 structs*

### [`break_overrides::AsciiLineBreakTableBuilder`](break_overrides/AsciiLineBreakTableBuilder.md)

*1 function*

### [`builder`](builder.md)

*3 structs*

### [`builder::StyleRunBuilder`](builder/StyleRunBuilder.md)

*2 functions*

### [`context`](context.md)

*1 struct*

### [`context::LayoutContext`](context/LayoutContext.md)

*3 functions*

### [`editing::cursor`](editing/cursor.md)

*1 struct*

### [`editing::editor`](editing/editor.md)

*4 structs*

### [`editing::editor::PlainEditor`](editing/editor/PlainEditor.md)

*7 functions*

### [`editing::editor::PlainEditorDriver`](editing/editor/PlainEditorDriver.md)

*3 functions*

### [`editing::selection`](editing/selection.md)

*1 struct*

### [`editing::selection::Selection`](editing/selection/Selection.md)

*2 functions*

### [`font`](font.md)

*1 struct*

### [`inline_box`](inline_box.md)

*1 enum, 1 struct*

### [`layout`](layout.md)

*4 structs*

### [`layout::alignment`](layout/alignment.md)

*1 enum, 1 struct*

### [`layout::cluster`](layout/cluster.md)

*2 enums, 2 structs*

### [`layout::cluster::Cluster`](layout/cluster/Cluster.md)

*1 function*

### [`layout::data`](layout/data.md)

*1 enum*

### [`layout::glyph`](layout/glyph.md)

*1 struct*

### [`layout::layout`](layout/layout.md)

*1 struct*

### [`layout::layout::Layout`](layout/layout/Layout.md)

*4 functions*

### [`layout::line`](layout/line.md)

*1 enum, 4 structs*

### [`layout::line_break`](layout/line_break.md)

*1 enum, 5 structs*

### [`layout::line_break::BreakLines`](layout/line_break/BreakLines.md)

*2 functions*

### [`layout::run`](layout/run.md)

*2 structs*

### [`style`](style.md)

*1 struct, 3 enums*

### [`style::brush`](style/brush.md)

*1 trait*

### [`style::font`](style/font.md)

*2 enums*

### [`style::styleset`](style/styleset.md)

*1 struct*

### [`style::styleset::StyleSet`](style/styleset/StyleSet.md)

*1 function*

### [`util`](util.md)

*1 struct*

