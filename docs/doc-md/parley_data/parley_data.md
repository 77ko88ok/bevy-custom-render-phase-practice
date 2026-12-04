**parley_data**

# Module: parley_data

## Contents

**Modules**

- [`generated`](#generated) - Baked data (`PackTab` tables).

**Structs**

- [`Properties`](#properties) - Unicode character properties relevant for text analysis.

---

## parley_data::Properties

*Struct*

Unicode character properties relevant for text analysis.

**Tuple Struct**: `()`

**Methods:**

- `fn get(ch: char) -> Self` - Returns the properties for a given character.
- `fn new(script: Script, gc: GeneralCategory, gcb: GraphemeClusterBreak, bidi: BidiClass, is_emoji_or_pictographic: bool, is_variation_selector: bool, is_region_indicator: bool, is_mandatory_linebreak: bool) -> Self` - Creates a new [`Properties`] from the given properties
- `fn script(self: &Self) -> Script` - Returns the script for the character.
- `fn general_category(self: &Self) -> GeneralCategory` - Returns the general category for the character.
- `fn grapheme_cluster_break(self: &Self) -> GraphemeClusterBreak` - Returns the grapheme cluster break for the character.
- `fn bidi_class(self: &Self) -> BidiClass` - Returns the bidirectional class for the character.
- `fn is_emoji_or_pictograph(self: &Self) -> bool` - Returns whether the character is an emoji or pictograph.
- `fn is_variation_selector(self: &Self) -> bool` - Returns whether the character is a variation selector.
- `fn is_region_indicator(self: &Self) -> bool` - Returns whether the character is a region indicator.
- `fn is_mandatory_linebreak(self: &Self) -> bool` - Returns whether the character is a mandatory linebreak.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: generated

Baked data (`PackTab` tables).
Backing data for composite properties (PackTab, compression=5, unsafe=false)



