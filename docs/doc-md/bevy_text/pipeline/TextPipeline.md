**bevy_text > pipeline > TextPipeline**

# Module: pipeline::TextPipeline

## Contents

**Functions**

- [`create_text_measure`](#create_text_measure) - Queues text for measurement.
- [`update_text_layout_info`](#update_text_layout_info) - Update [`TextLayoutInfo`] with the new [`PositionedGlyph`] layout.

---

## bevy_text::pipeline::TextPipeline::create_text_measure

*Function*

Queues text for measurement.

```rust
fn create_text_measure<'a, impl Iterator<Item = (Entity, usize, TextElement<'a>)>>(self: & mut Self, entity: Entity, fonts: &Assets<Font>, text_spans: impl Trait, scale_factor: f32, layout: &TextLayout, computed: & mut ComputedTextBlock, font_system: & mut FontCx, layout_cx: & mut LayoutCx, logical_viewport_size: Vec2, base_rem_size: RemSize) -> Result<TextMeasureInfo, TextError>
```



## bevy_text::pipeline::TextPipeline::update_text_layout_info

*Function*

Update [`TextLayoutInfo`] with the new [`PositionedGlyph`] layout.

```rust
fn update_text_layout_info(self: & mut Self, layout_info: & mut TextLayoutInfo, font_atlas_set: & mut FontAtlasSet, textures: & mut Assets<Image>, computed: & mut ComputedTextBlock, scale_cx: & mut ScaleCx, bounds: TextBounds, justify: Justify, hinting: FontHinting) -> Result<(), TextError>
```



