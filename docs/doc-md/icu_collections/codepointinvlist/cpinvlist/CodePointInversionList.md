**icu_collections > codepointinvlist > cpinvlist > CodePointInversionList**

# Module: codepointinvlist::cpinvlist::CodePointInversionList

## Contents

**Functions**

- [`all`](#all) - Returns [`CodePointInversionList`] spanning entire Unicode range
- [`position`](#position) - Returns the index of `query` in the [`CodePointInversionList`], or `None` if it is not contained.

---

## icu_collections::codepointinvlist::cpinvlist::CodePointInversionList::all

*Function*

Returns [`CodePointInversionList`] spanning entire Unicode range

The range spans from `0x0 -> 0x10FFFF` inclusive.
  
# Examples

```
use icu::collections::codepointinvlist::CodePointInversionList;

let expected = [0x0, (char::MAX as u32) + 1];
assert_eq!(
    CodePointInversionList::all().get_inversion_list_vec(),
    expected
);
assert_eq!(
    CodePointInversionList::all().size(),
    (expected[1] - expected[0]) as usize
);
```

```rust
fn all() -> Self
```



## icu_collections::codepointinvlist::cpinvlist::CodePointInversionList::position

*Function*

Returns the index of `query` in the [`CodePointInversionList`], or `None` if it is not contained.

# Examples

```
use icu::collections::codepointinvlist::CodePointInversionList;
let example_list = [0x41, 0x43, 0x44, 0x45];
let example = CodePointInversionList::try_from_u32_inversion_list_slice(
    &example_list,
)
.unwrap();
assert_eq!(example.position('A'), Some(0));
assert_eq!(example.position('B'), Some(1));
assert_eq!(example.position('C'), None);
assert_eq!(example.position('D'), Some(2));
```

```rust
fn position(self: &Self, query: char) -> Option<usize>
```



