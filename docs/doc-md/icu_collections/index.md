# icu_collections

Efficient collections for Unicode data.

This module is published as its own crate ([`icu_collections`](https://docs.rs/icu_collections/latest/icu_collections/))
and as part of the [`icu`](https://docs.rs/icu/latest/icu/) crate. See the latter for more details on the ICU4X project.

ICU4X [`CodePointTrie`](crate::codepointtrie::CodePointTrie) provides a read-only view of `CodePointTrie` data that is exported
from ICU4C. Detailed information about the design of the data structure can be found in the documentation
for the [`CodePointTrie`](crate::codepointtrie::CodePointTrie) struct.

ICU4X [`CodePointInversionList`](`crate::codepointinvlist::CodePointInversionList`) provides necessary functionality for highly efficient querying of sets of Unicode characters.
It is an implementation of the existing [ICU4C UnicodeSet API](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/classicu_1_1UnicodeSet.html).

ICU4X [`Char16Trie`](`crate::char16trie::Char16Trie`) provides a data structure for a space-efficient and time-efficient lookup of
sequences of 16-bit units (commonly but not necessarily UTF-16 code units)
which map to integer values.
It is an implementation of the existing [ICU4C UCharsTrie](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/classicu_1_1UCharsTrie.html)
/ [ICU4J CharsTrie](https://unicode-org.github.io/icu-docs/apidoc/released/icu4j/com/ibm/icu/util/CharsTrie.html) API.

## Modules

### [`icu_collections`](icu_collections.md)

*4 modules*

### [`char16trie::trie`](char16trie/trie.md)

*1 enum, 3 structs*

### [`codepointinvlist`](codepointinvlist.md)

*2 structs*

### [`codepointinvlist::cpinvlist`](codepointinvlist/cpinvlist.md)

*2 structs*

### [`codepointinvlist::cpinvlist::CodePointInversionList`](codepointinvlist/cpinvlist/CodePointInversionList.md)

*2 functions*

### [`codepointinvliststringlist`](codepointinvliststringlist.md)

*1 enum, 2 structs*

### [`codepointinvliststringlist::CodePointInversionListAndStringList`](codepointinvliststringlist/CodePointInversionListAndStringList.md)

*1 function*

### [`codepointtrie`](codepointtrie.md)

*1 module*

### [`codepointtrie::cptrie`](codepointtrie/cptrie.md)

*2 enums, 2 traits, 7 structs*

### [`codepointtrie::cptrie::CodePointTrie`](codepointtrie/cptrie/CodePointTrie.md)

*3 functions*

### [`codepointtrie::error`](codepointtrie/error.md)

*1 enum*

### [`codepointtrie::planes`](codepointtrie/planes.md)

*1 function*

