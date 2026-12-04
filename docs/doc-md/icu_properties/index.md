# icu_properties

Definitions of [Unicode Properties] and APIs for
retrieving property data in an appropriate data structure.

This module is published as its own crate ([`icu_properties`](https://docs.rs/icu_properties/latest/icu_properties/))
and as part of the [`icu`](https://docs.rs/icu/latest/icu/) crate. See the latter for more details on the ICU4X project.

APIs that return a [`CodePointSetData`] exist for binary properties and certain enumerated
properties.

APIs that return a [`CodePointMapData`] exist for certain enumerated properties.

# Examples

## Property data as `CodePointSetData`s

```
use icu::properties::{CodePointSetData, CodePointMapData};
use icu::properties::props::{GeneralCategory, Emoji};

// A binary property as a `CodePointSetData`

assert!(CodePointSetData::new::<Emoji>().contains('🎃')); // U+1F383 JACK-O-LANTERN
assert!(!CodePointSetData::new::<Emoji>().contains('木')); // U+6728

// An individual enumerated property value as a `CodePointSetData`

let line_sep_data = CodePointMapData::<GeneralCategory>::new()
    .get_set_for_value(GeneralCategory::LineSeparator);
let line_sep = line_sep_data.as_borrowed();

assert!(line_sep.contains('\u{2028}'));
assert!(!line_sep.contains('\u{2029}'));
```

## Property data as `CodePointMapData`s

```
use icu::properties::CodePointMapData;
use icu::properties::props::Script;

assert_eq!(CodePointMapData::<Script>::new().get('🎃'), Script::Common); // U+1F383 JACK-O-LANTERN
assert_eq!(CodePointMapData::<Script>::new().get('木'), Script::Han); // U+6728
```

# Harfbuzz

The `harfbuzz_traits` Cargo feature can be used to add implementations of the [`harfbuzz_traits`] to
`CodePointMap<GeneralCategory>`, `CodePointMap<BidiMirroringGlyph>`, and to enable the
[`script::HarfbuzzScriptData`] type.

[`ICU4X`]: ../icu/index.html
[Unicode Properties]: https://unicode-org.github.io/icu/userguide/strings/properties.html
[`CodePointSetData`]: crate::CodePointSetData
[`CodePointMapData`]: crate::CodePointMapData

## Modules

### [`icu_properties`](icu_properties.md)

*3 modules*

### [`bidi`](bidi.md)

*1 enum, 1 struct*

### [`code_point_map`](code_point_map.md)

*1 trait, 2 structs*

### [`code_point_map::CodePointMapData`](code_point_map/CodePointMapData.md)

*1 function*

### [`code_point_map::CodePointMapDataBorrowed`](code_point_map/CodePointMapDataBorrowed.md)

*1 function*

### [`code_point_set`](code_point_set.md)

*1 trait, 2 structs*

### [`code_point_set::CodePointSetData`](code_point_set/CodePointSetData.md)

*3 functions*

### [`code_point_set::CodePointSetDataBorrowed`](code_point_set/CodePointSetDataBorrowed.md)

*1 function*

### [`emoji`](emoji.md)

*1 trait, 2 structs*

### [`emoji::EmojiSetData`](emoji/EmojiSetData.md)

*1 function*

### [`emoji::EmojiSetDataBorrowed`](emoji/EmojiSetDataBorrowed.md)

*2 functions*

### [`enum_values`](enum_values.md)

*1 enum, 1 struct*

### [`names`](names.md)

*3 traits, 6 structs*

### [`names::PropertyNamesLong`](names/PropertyNamesLong.md)

*2 functions*

### [`names::PropertyNamesShort`](names/PropertyNamesShort.md)

*2 functions*

### [`names::PropertyParser`](names/PropertyParser.md)

*2 functions*

### [`private`](private.md)

*1 trait*

### [`props`](props.md)

*88 structs*

### [`provider`](provider.md)

*1 constant, 1 module, 3 enums, 91 structs*

### [`provider::names`](provider/names.md)

*53 structs*

### [`script`](script.md)

*3 structs*

### [`script::ScriptWithExtensions`](script/ScriptWithExtensions.md)

*2 functions*

### [`script::ScriptWithExtensionsBorrowed`](script/ScriptWithExtensionsBorrowed.md)

*3 functions*

