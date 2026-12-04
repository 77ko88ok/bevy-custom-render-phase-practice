**icu_locale_core > langid > LanguageIdentifier**

# Module: langid::LanguageIdentifier

## Contents

**Functions**

- [`strict_cmp`](#strict_cmp) - Compare this [`LanguageIdentifier`] with BCP-47 bytes.
- [`total_cmp`](#total_cmp) - Compare this [`LanguageIdentifier`] with another [`LanguageIdentifier`] field-by-field.
- [`try_from_str`](#try_from_str) - A constructor which takes a utf8 slice, parses it and

---

## icu_locale_core::langid::LanguageIdentifier::strict_cmp

*Function*

Compare this [`LanguageIdentifier`] with BCP-47 bytes.

The return value is equivalent to what would happen if you first converted this
[`LanguageIdentifier`] to a BCP-47 string and then performed a byte comparison.

This function is case-sensitive and results in a *total order*, so it is appropriate for
binary search. The only argument producing [`Ordering::Equal`] is `self.to_string()`.

# Examples

Sorting a list of langids with this method requires converting one of them to a string:

```
use icu::locale::LanguageIdentifier;
use std::cmp::Ordering;
use writeable::Writeable;

// Random input order:
let bcp47_strings: &[&str] = &[
    "ar-Latn",
    "zh-Hant-TW",
    "zh-TW",
    "und-fonipa",
    "zh-Hant",
    "ar-SA",
];

let mut langids = bcp47_strings
    .iter()
    .map(|s| s.parse().unwrap())
    .collect::<Vec<LanguageIdentifier>>();
langids.sort_by(|a, b| {
    let b = b.write_to_string();
    a.strict_cmp(b.as_bytes())
});
let strict_cmp_strings = langids
    .iter()
    .map(|l| l.to_string())
    .collect::<Vec<String>>();

// Output ordering, sorted alphabetically
let expected_ordering: &[&str] = &[
    "ar-Latn",
    "ar-SA",
    "und-fonipa",
    "zh-Hant",
    "zh-Hant-TW",
    "zh-TW",
];

assert_eq!(expected_ordering, strict_cmp_strings);
```

```rust
fn strict_cmp(self: &Self, other: &[u8]) -> Ordering
```



## icu_locale_core::langid::LanguageIdentifier::total_cmp

*Function*

Compare this [`LanguageIdentifier`] with another [`LanguageIdentifier`] field-by-field.
The result is a total ordering sufficient for use in a [`BTreeSet`].

Unlike [`LanguageIdentifier::strict_cmp`], the ordering may or may not be equivalent
to string ordering, and it may or may not be stable across ICU4X releases.

# Examples

This method returns a nonsensical ordering derived from the fields of the struct:

```
use icu::locale::LanguageIdentifier;
use std::cmp::Ordering;

// Input strings, sorted alphabetically
let bcp47_strings: &[&str] = &[
    "ar-Latn",
    "ar-SA",
    "und-fonipa",
    "zh-Hant",
    "zh-Hant-TW",
    "zh-TW",
];
assert!(bcp47_strings.windows(2).all(|w| w[0] < w[1]));

let mut langids = bcp47_strings
    .iter()
    .map(|s| s.parse().unwrap())
    .collect::<Vec<LanguageIdentifier>>();
langids.sort_by(LanguageIdentifier::total_cmp);
let total_cmp_strings = langids
    .iter()
    .map(|l| l.to_string())
    .collect::<Vec<String>>();

// Output ordering, sorted arbitrarily
let expected_ordering: &[&str] = &[
    "ar-SA",
    "ar-Latn",
    "und-fonipa",
    "zh-TW",
    "zh-Hant",
    "zh-Hant-TW",
];

assert_eq!(expected_ordering, total_cmp_strings);
```

Use a wrapper to add a [`LanguageIdentifier`] to a [`BTreeSet`]:

```no_run
use icu::locale::LanguageIdentifier;
use std::cmp::Ordering;
use std::collections::BTreeSet;

#[derive(PartialEq, Eq)]
struct LanguageIdentifierTotalOrd(LanguageIdentifier);

impl Ord for LanguageIdentifierTotalOrd {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl PartialOrd for LanguageIdentifierTotalOrd {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

BTreeSet::<LanguageIdentifierTotalOrd>::new();
```

[`BTreeSet`]: alloc::collections::BTreeSet

```rust
fn total_cmp(self: &Self, other: &Self) -> Ordering
```



## icu_locale_core::langid::LanguageIdentifier::try_from_str

*Function*

A constructor which takes a utf8 slice, parses it and
produces a well-formed [`LanguageIdentifier`].

✨ *Enabled with the `alloc` Cargo feature.*

Note: Support for the legacy `_` separator has been dropped since 2.0.0.
Users of ICU4X need to convert the `_` to `-` before calling the
function.

# Examples

```
use icu::locale::LanguageIdentifier;

LanguageIdentifier::try_from_str("en-US").expect("Parsing failed");
```

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



