**bevy_text > text > FontFeaturesBuilder**

# Module: text::FontFeaturesBuilder

## Contents

**Functions**

- [`enable`](#enable) - Enable an OpenType feature.
- [`set`](#set) - Set an OpenType feature to a specific value.

---

## bevy_text::text::FontFeaturesBuilder::enable

*Function*

Enable an OpenType feature.

Most OpenType features are on/off switches, so this is a convenience method that sets the
feature's value to "1" (enabled). For non-boolean features, see [`FontFeaturesBuilder::set`].

```rust
fn enable(self: Self, feature_tag: FontFeatureTag) -> Self
```



## bevy_text::text::FontFeaturesBuilder::set

*Function*

Set an OpenType feature to a specific value.

For most features, the [`FontFeaturesBuilder::enable`] method should be used instead. A few
features, such as "wght", take numeric values, so this method may be used for these cases.

```rust
fn set(self: Self, feature_tag: FontFeatureTag, value: u32) -> Self
```



