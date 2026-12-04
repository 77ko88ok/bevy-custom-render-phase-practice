**icu_collections > codepointtrie > cptrie > CodePointTrie**

# Module: codepointtrie::cptrie::CodePointTrie

## Contents

**Functions**

- [`get`](#get) - Returns the value that is associated with `char` in this [`CodePointTrie`].
- [`get_range`](#get_range) - Returns a [`CodePointMapRange`] struct which represents a range of code
- [`iter_ranges`](#iter_ranges) - Yields an [`Iterator`] returning ranges of consecutive code points that

---

## icu_collections::codepointtrie::cptrie::CodePointTrie::get

*Function*

Returns the value that is associated with `char` in this [`CodePointTrie`].

# Examples

```
use icu::collections::codepointtrie::planes;
let trie = planes::get_planes_trie();

assert_eq!(0, trie.get('A')); // 'A' as u32
assert_eq!(0, trie.get('Ꮰ')); // 'Ꮰ' as u32
assert_eq!(1, trie.get('𐁄')); // '𐁄' as u32
```

```rust
fn get(self: &Self, c: char) -> T
```



## icu_collections::codepointtrie::cptrie::CodePointTrie::get_range

*Function*

Returns a [`CodePointMapRange`] struct which represents a range of code
points associated with the same trie value. The returned range will be
the longest stretch of consecutive code points starting at `start` that
share this value.

This method is designed to use the internal details of
the structure of [`CodePointTrie`] to be optimally efficient. This will
outperform a naive approach that just uses [`CodePointTrie::get()`].

This method provides lower-level functionality that can be used in the
implementation of other methods that are more convenient to the user.
To obtain an optimal partition of the code point space for
this trie resulting in the fewest number of ranges, see
[`CodePointTrie::iter_ranges()`].

# Examples

```
use icu::collections::codepointtrie::planes;

let trie = planes::get_planes_trie();

const CODE_POINT_MAX: u32 = 0x10ffff;
let start = 0x1_0000;
let exp_end = 0x1_ffff;

let start_val = trie.get32(start);
assert_eq!(trie.get32(exp_end), start_val);
assert_ne!(trie.get32(exp_end + 1), start_val);

use icu::collections::codepointtrie::CodePointMapRange;

let cpm_range: CodePointMapRange<u8> = trie.get_range(start).unwrap();

assert_eq!(cpm_range.range.start(), &start);
assert_eq!(cpm_range.range.end(), &exp_end);
assert_eq!(cpm_range.value, start_val);

// `start` can be any code point, whether or not it lies on the boundary
// of a maximally large range that still contains `start`

let submaximal_1_start = start + 0x1234;
let submaximal_1 = trie.get_range(submaximal_1_start).unwrap();
assert_eq!(submaximal_1.range.start(), &0x1_1234);
assert_eq!(submaximal_1.range.end(), &0x1_ffff);
assert_eq!(submaximal_1.value, start_val);

let submaximal_2_start = start + 0xffff;
let submaximal_2 = trie.get_range(submaximal_2_start).unwrap();
assert_eq!(submaximal_2.range.start(), &0x1_ffff);
assert_eq!(submaximal_2.range.end(), &0x1_ffff);
assert_eq!(submaximal_2.value, start_val);
```

```rust
fn get_range(self: &Self, start: u32) -> Option<CodePointMapRange<T>>
```



## icu_collections::codepointtrie::cptrie::CodePointTrie::iter_ranges

*Function*

Yields an [`Iterator`] returning ranges of consecutive code points that
share the same value in the [`CodePointTrie`], as given by
[`CodePointTrie::get_range()`].

# Examples

```
use core::ops::RangeInclusive;
use icu::collections::codepointtrie::CodePointMapRange;
use icu::collections::codepointtrie::planes;

let planes_trie = planes::get_planes_trie();

let mut ranges = planes_trie.iter_ranges();

for plane in 0..=16 {
    let exp_start = plane * 0x1_0000;
    let exp_end = exp_start + 0xffff;
    assert_eq!(
        ranges.next(),
        Some(CodePointMapRange {
            range: exp_start..=exp_end,
            value: plane as u8
        })
    );
}

// Hitting the end of the iterator returns `None`, as will subsequent
// calls to .next().
assert_eq!(ranges.next(), None);
assert_eq!(ranges.next(), None);
```

```rust
fn iter_ranges(self: &Self) -> CodePointMapRangeIterator<T>
```



