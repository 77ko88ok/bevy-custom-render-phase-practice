**icu_properties > code_point_map > CodePointMapDataBorrowed**

# Module: code_point_map::CodePointMapDataBorrowed

## Contents

**Functions**

- [`get`](#get) - Get the value this map has associated with code point `ch`

---

## icu_properties::code_point_map::CodePointMapDataBorrowed::get

*Function*

Get the value this map has associated with code point `ch`

# Example

```
use icu::properties::CodePointMapData;
use icu::properties::props::GeneralCategory;

let gc = CodePointMapData::<GeneralCategory>::new();

assert_eq!(gc.get('木'), GeneralCategory::OtherLetter);  // U+6728
assert_eq!(gc.get('🎃'), GeneralCategory::OtherSymbol);  // U+1F383 JACK-O-LANTERN
```

```rust
fn get(self: Self, ch: char) -> T
```



