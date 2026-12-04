**icu_locale_core > locale > Locale**

# Module: locale::Locale

## Contents

**Functions**

- [`strict_cmp`](#strict_cmp) - Compare this [`Locale`] with BCP-47 bytes.
- [`total_cmp`](#total_cmp) - Returns an ordering suitable for use in [`BTreeSet`].
- [`try_from_str`](#try_from_str) - A constructor which takes a utf8 slice, parses it and

---

## icu_locale_core::locale::Locale::strict_cmp

*Function*

Compare this [`Locale`] with BCP-47 bytes.

The return value is equivalent to what would happen if you first converted this
[`Locale`] to a BCP-47 string and then performed a byte comparison.

This function is case-sensitive and results in a *total order*, so it is appropriate for
binary search. The only argument producing [`Ordering::Equal`] is `self.to_string()`.

# Examples

Sorting a list of locales with this method requires converting one of them to a string:

```
use icu::locale::Locale;
use std::cmp::Ordering;
use writeable::Writeable;

// Random input order:
let bcp47_strings: &[&str] = &[
    "und-u-ca-hebrew",
    "ar-Latn",
    "zh-Hant-TW",
    "zh-TW",
    "und-fonipa",
    "zh-Hant",
    "ar-SA",
];

let mut locales = bcp47_strings
    .iter()
    .map(|s| s.parse().unwrap())
    .collect::<Vec<Locale>>();
locales.sort_by(|a, b| {
    let b = b.write_to_string();
    a.strict_cmp(b.as_bytes())
});
let strict_cmp_strings = locales
    .iter()
    .map(|l| l.to_string())
    .collect::<Vec<String>>();

// Output ordering, sorted alphabetically
let expected_ordering: &[&str] = &[
    "ar-Latn",
    "ar-SA",
    "und-fonipa",
    "und-u-ca-hebrew",
    "zh-Hant",
    "zh-Hant-TW",
    "zh-TW",
];

assert_eq!(expected_ordering, strict_cmp_strings);
```

```rust
fn strict_cmp(self: &Self, other: &[u8]) -> Ordering
```



## icu_locale_core::locale::Locale::total_cmp

*Function*

Returns an ordering suitable for use in [`BTreeSet`].

Unlike [`Locale::strict_cmp`], the ordering may or may not be equivalent
to string ordering, and it may or may not be stable across ICU4X releases.

# Examples

This method returns a nonsensical ordering derived from the fields of the struct:

```
use icu::locale::Locale;
use std::cmp::Ordering;

// Input strings, sorted alphabetically
let bcp47_strings: &[&str] = &[
    "ar-Latn",
    "ar-SA",
    "und-fonipa",
    "und-u-ca-hebrew",
    "zh-Hant",
    "zh-Hant-TW",
    "zh-TW",
];
assert!(bcp47_strings.windows(2).all(|w| w[0] < w[1]));

let mut locales = bcp47_strings
    .iter()
    .map(|s| s.parse().unwrap())
    .collect::<Vec<Locale>>();
locales.sort_by(Locale::total_cmp);
let total_cmp_strings = locales
    .iter()
    .map(|l| l.to_string())
    .collect::<Vec<String>>();

// Output ordering, sorted arbitrarily
let expected_ordering: &[&str] = &[
    "ar-SA",
    "ar-Latn",
    "und-u-ca-hebrew",
    "und-fonipa",
    "zh-TW",
    "zh-Hant",
    "zh-Hant-TW",
];

assert_eq!(expected_ordering, total_cmp_strings);
```

Use a wrapper to add a [`Locale`] to a [`BTreeSet`]:

```no_run
use icu::locale::Locale;
use std::cmp::Ordering;
use std::collections::BTreeSet;

#[derive(PartialEq, Eq)]
struct LocaleTotalOrd(Locale);

impl Ord for LocaleTotalOrd {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl PartialOrd for LocaleTotalOrd {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

BTreeSet::<LocaleTotalOrd>::new();
```

[`BTreeSet`]: alloc::collections::BTreeSet

```rust
fn total_cmp(self: &Self, other: &Self) -> Ordering
```



## icu_locale_core::locale::Locale::try_from_str

*Function*

A constructor which takes a utf8 slice, parses it and
produces a well-formed [`Locale`].

✨ *Enabled with the `alloc` Cargo feature.*

Note: Support for the legacy `_` separator has been dropped since 2.0.0.
Users of ICU4X need to convert the `_` to `-` before calling the
function.

# Examples

```
use icu::locale::Locale;

Locale::try_from_str("en-US-u-hc-h12").unwrap();
```

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



