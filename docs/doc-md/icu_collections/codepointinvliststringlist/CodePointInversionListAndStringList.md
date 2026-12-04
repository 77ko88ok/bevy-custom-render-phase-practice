**icu_collections > codepointinvliststringlist > CodePointInversionListAndStringList**

# Module: codepointinvliststringlist::CodePointInversionListAndStringList

## Contents

**Functions**

- [`contains_str`](#contains_str)

---

## icu_collections::codepointinvliststringlist::CodePointInversionListAndStringList::contains_str

*Function*


# Examples
```
use icu::collections::codepointinvlist::CodePointInversionList;
use icu::collections::codepointinvliststringlist::CodePointInversionListAndStringList;
use zerovec::VarZeroVec;

let cp_slice = &[0, 0x1_0000, 0x10_FFFF, 0x11_0000];
let cp_list =
   CodePointInversionList::try_from_u32_inversion_list_slice(cp_slice).unwrap();
let str_slice = &["", "bmp_max", "unicode_max", "zero"];
let str_list = VarZeroVec::<str>::from(str_slice);

let cpilsl = CodePointInversionListAndStringList::try_from(cp_list, str_list).unwrap();

assert!(cpilsl.contains_str("bmp_max"));
assert!(cpilsl.contains_str(""));
assert!(cpilsl.contains_str("A"));
assert!(cpilsl.contains_str("ቔ"));  // U+1254 ETHIOPIC SYLLABLE QHEE
assert!(!cpilsl.contains_str("bazinga!"));
```

```rust
fn contains_str(self: &Self, s: &str) -> bool
```



