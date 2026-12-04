**icu_collections**

# Module: icu_collections

## Contents

**Modules**

- [`char16trie`](#char16trie) - This module provides a data structure for a space-efficient and time-efficient lookup of
- [`codepointinvlist`](#codepointinvlist) - This module provides necessary functionality for highly efficient querying of sets of Unicode characters.
- [`codepointinvliststringlist`](#codepointinvliststringlist) - This module provides functionality for querying of sets of Unicode code points and strings.
- [`codepointtrie`](#codepointtrie) - This module provides a data structure for an time-efficient lookup of values

---

## Module: char16trie

This module provides a data structure for a space-efficient and time-efficient lookup of
sequences of 16-bit units (commonly but not necessarily UTF-16 code units)
which map to integer values.

It is an implementation of the existing [ICU4C UCharsTrie](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/classicu_1_1UCharsTrie.html)
/ [ICU4J CharsTrie](https://unicode-org.github.io/icu-docs/apidoc/released/icu4j/com/ibm/icu/util/CharsTrie.html) API.

## Architecture

ICU4X [`Char16Trie`] is designed to provide a read-only view of `UCharsTrie` data that is exported from ICU4C.

## Examples

### Querying a `Char16Trie`

```rust
use icu::collections::char16trie::Char16Trie;
use zerovec::ZeroVec;

// A Char16Trie containing the ASCII characters mapping 'a' to 1 and 'ab'
// to 100.
let trie_data = [48, 97, 176, 98, 32868];
let trie = Char16Trie::new(ZeroVec::from_slice_or_alloc(&trie_data));

let mut cursor = trie.cursor();
cursor.step('a');
assert_eq!(cursor.value(), Some(1));
assert!(!cursor.is_empty());
cursor.step('b');
assert_eq!(cursor.value(), Some(100));
assert!(cursor.is_empty());
cursor.step('c');
assert_eq!(cursor.value(), None);
assert!(cursor.is_empty());
```

[`ICU4X`]: ../icu/index.html



## Module: codepointinvlist

This module provides necessary functionality for highly efficient querying of sets of Unicode characters.

It is an implementation of the code point portion of the existing
[ICU4C UnicodeSet API](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/classicu_1_1UnicodeSet.html).

# Architecture
ICU4X [`CodePointInversionList`] is split up into independent levels, with [`CodePointInversionList`] representing the membership/query API,
and [`CodePointInversionListBuilder`] representing the builder API.

# Examples:

## Creating a `CodePointInversionList`

`CodePointSets` are created from either serialized [`CodePointSets`](CodePointInversionList),
represented by [inversion lists](https://unicode-org.github.io/icu/userguide/strings/properties.html),
the [`CodePointInversionListBuilder`], or from the Properties API.

```
use icu::collections::codepointinvlist::{
    CodePointInversionList, CodePointInversionListBuilder,
};

let mut builder = CodePointInversionListBuilder::new();
builder.add_range('A'..='Z');
let set: CodePointInversionList = builder.build();

assert!(set.contains('A'));
```

## Querying a `CodePointInversionList`

Currently, you can check if a character/range of characters exists in the [`CodePointInversionList`], or iterate through the characters.

```
use icu::collections::codepointinvlist::{
    CodePointInversionList, CodePointInversionListBuilder,
};

let mut builder = CodePointInversionListBuilder::new();
builder.add_range('A'..='Z');
let set: CodePointInversionList = builder.build();

assert!(set.contains('A'));
assert!(set.contains_range('A'..='C'));
assert_eq!(set.iter_chars().next(), Some('A'));
```

[`ICU4X`]: ../icu/index.html



## Module: codepointinvliststringlist

This module provides functionality for querying of sets of Unicode code points and strings.

It depends on [`CodePointInversionList`] to efficiently represent Unicode code points, while
it also maintains a list of strings in the set.

It is an implementation of the existing [ICU4C UnicodeSet API](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/classicu_1_1UnicodeSet.html).



## Module: codepointtrie

This module provides a data structure for an time-efficient lookup of values
associated to code points.

It is an implementation of the existing [ICU4C UCPTrie](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/ucptrie_8h.html)
/ [ICU4J CodePointTrie](https://unicode-org.github.io/icu-docs/apidoc/dev/icu4j/) API.

# Architecture

ICU4X [`CodePointTrie`] is designed to provide a read-only view of [`CodePointTrie`] data that is exported
from ICU4C. Detailed information about the design of the data structure can be found in the documentation
for the [`CodePointTrie`] struct.

# Examples

## Querying a `CodePointTrie`

```
use icu::collections::codepointtrie::planes;
let trie = planes::get_planes_trie();

assert_eq!(0, trie.get32(0x41)); // 'A' as u32
assert_eq!(0, trie.get32(0x13E0)); // 'Ꮰ' as u32
assert_eq!(1, trie.get32(0x10044)); // '𐁄' as u32
```

[`ICU4X`]: ../icu/index.html



