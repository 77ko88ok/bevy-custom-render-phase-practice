**icu_properties > code_point_set > CodePointSetDataBorrowed**

# Module: code_point_set::CodePointSetDataBorrowed

## Contents

**Functions**

- [`contains`](#contains) - Check if the set contains a character

---

## icu_properties::code_point_set::CodePointSetDataBorrowed::contains

*Function*

Check if the set contains a character

```rust
use icu::properties::CodePointSetData;
use icu::properties::props::Alphabetic;

let alphabetic = CodePointSetData::new::<Alphabetic>();

assert!(!alphabetic.contains('3'));
assert!(!alphabetic.contains('੩'));  // U+0A69 GURMUKHI DIGIT THREE
assert!(alphabetic.contains('A'));
assert!(alphabetic.contains('Ä'));  // U+00C4 LATIN CAPITAL LETTER A WITH DIAERESIS
```

```rust
fn contains(self: Self, ch: char) -> bool
```



