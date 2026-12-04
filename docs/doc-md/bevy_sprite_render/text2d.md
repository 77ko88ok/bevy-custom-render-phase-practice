**bevy_sprite_render > text2d**

# Module: text2d

## Contents

**Functions**

- [`extract_text2d_sprite`](#extract_text2d_sprite) - This system extracts the sprites from the 2D text components and adds them to the

---

## bevy_sprite_render::text2d::extract_text2d_sprite

*Function*

This system extracts the sprites from the 2D text components and adds them to the
"render world".

```rust
fn extract_text2d_sprite(commands: bevy_ecs::Commands, extracted_sprites: bevy_ecs::ResMut<crate::ExtractedSprites>, extracted_slices: bevy_ecs::ResMut<crate::ExtractedSlices>, text2d_query: bevy_render::Extract<bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_camera::visibility::ViewVisibility, &bevy_text::ComputedTextBlock, &bevy_text::TextLayoutInfo, &bevy_text::TextBounds, &bevy_sprite::Anchor, Option<&bevy_sprite::Text2dShadow>, &bevy_transform::prelude::GlobalTransform)>>, text_colors: bevy_render::Extract<bevy_ecs::Query<&bevy_text::TextColor>>, text_background_colors_query: bevy_render::Extract<bevy_ecs::Query<&bevy_text::TextBackgroundColor>>, decoration_query: bevy_render::Extract<bevy_ecs::Query<(&bevy_text::TextColor, bevy_ecs::query::Has<bevy_text::Strikethrough>, bevy_ecs::query::Has<bevy_text::Underline>, Option<&bevy_text::StrikethroughColor>, Option<&bevy_text::UnderlineColor>)>>)
```



