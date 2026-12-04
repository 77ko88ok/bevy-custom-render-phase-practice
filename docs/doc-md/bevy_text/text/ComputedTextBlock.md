**bevy_text > text > ComputedTextBlock**

# Module: text::ComputedTextBlock

## Contents

**Functions**

- [`entities`](#entities) - Accesses entities in this block.

---

## bevy_text::text::ComputedTextBlock::entities

*Function*

Accesses entities in this block.

Can be used to look up [`TextFont`] components for glyphs in [`TextLayoutInfo`] using the `section_index`
stored there.

```rust
fn entities(self: &Self) -> &[TextEntity]
```



