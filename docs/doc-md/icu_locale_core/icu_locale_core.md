**icu_locale_core**

# Module: icu_locale_core

## Contents

**Modules**

- [`extensions`](#extensions) - Unicode Extensions provide a mechanism to extend the [`LanguageIdentifier`] with
- [`preferences`](#preferences) - This API provides necessary functionality for building user preferences structs.
- [`subtags`](#subtags) - Language Identifier and Locale contains a set of subtags
- [`zerovec`](#zerovec) - Documentation on zero-copy deserialization of locale types.

**Macros**

- [`data_locale`](#data_locale) - A macro allowing for compile-time construction of valid [`DataLocale`](crate::DataLocale)s.
- [`langid`](#langid) - A macro allowing for compile-time construction of valid [`LanguageIdentifier`]s.
- [`locale`](#locale) - A macro allowing for compile-time construction of valid [`Locale`]s.

---

## icu_locale_core::data_locale

*Declarative Macro*

A macro allowing for compile-time construction of valid [`DataLocale`](crate::DataLocale)s.

The macro will perform syntax normalization of the tag.

# Examples

```
use icu::locale::{DataLocale, data_locale};

const DE_AT: DataLocale = data_locale!("de-at");

let de_at: DataLocale = "de-at".parse().unwrap();

assert_eq!(DE_AT, de_at);
```

```rust
macro_rules! data_locale {
    ($locale:literal) => { ... };
}
```



## Module: extensions

Unicode Extensions provide a mechanism to extend the [`LanguageIdentifier`] with
additional bits of information - a combination of a [`LanguageIdentifier`] and [`Extensions`]
is called [`Locale`].

There are four types of extensions:

 * [`Unicode Extensions`] - marked as `u`.
 * [`Transform Extensions`] - marked as `t`.
 * [`Private Use Extensions`] - marked as `x`.
 * [`Other Extensions`] - marked as any `a-z` or `0-9` except `u`, `t`, and `x`.

One can think of extensions as a bag of extra information on top of basic 4 [`subtags`].

Notice: `Other` extension type is currently not supported.

# Examples

```
use icu::locale::Locale;
use icu::locale::extensions::unicode::{Key, Value};

let loc: Locale = "en-US-u-ca-buddhist-t-en-us-h0-hybrid-x-foo"
    .parse()
    .expect("Failed to parse.");

assert_eq!(loc.id.language, "en".parse().unwrap());
assert_eq!(loc.id.script, None);
assert_eq!(loc.id.region, Some("US".parse().unwrap()));
assert_eq!(loc.id.variants.len(), 0);

let key: Key = "ca".parse().expect("Parsing key failed.");
let value: Value = "buddhist".parse().expect("Parsing value failed.");
assert_eq!(loc.extensions.unicode.keywords.get(&key), Some(&value));
```

# Syntactic vs Semantic Extension Handling

This module is useful when you need to work with Locale extensions at a syntactic level,
perhaps for parsing or generating locale identifiers that include any syntactically valid
extensions.
For handling and validating known CLDR values with semantic meaning, see the
[`crate::preferences::extensions`] module.

[`LanguageIdentifier`]: super::LanguageIdentifier
[`Locale`]: super::Locale
[`subtags`]: super::subtags
[`Other Extensions`]: other
[`Private Use Extensions`]: private
[`Transform Extensions`]: transform
[`Unicode Extensions`]: unicode



## icu_locale_core::langid

*Declarative Macro*

A macro allowing for compile-time construction of valid [`LanguageIdentifier`]s.

The macro will perform syntax normalization of the tag.

# Examples

```
use icu::locale::{LanguageIdentifier, langid};

const DE_AT: LanguageIdentifier = langid!("de-at");

let de_at: LanguageIdentifier = "de-at".parse().unwrap();

assert_eq!(DE_AT, de_at);
```

*Note*: The macro cannot produce language identifiers with more than one variants due to const
limitations (see [`Heap Allocations in Constants`]):

```compile_fail,E0080
icu::locale::langid!("und-variant1-variant2");
```

Use runtime parsing instead:
```
"und-variant1-variant2"
    .parse::<icu::locale::LanguageIdentifier>()
    .unwrap();
```

[`LanguageIdentifier`]: crate::LanguageIdentifier
[`Heap Allocations in Constants`]: https://github.com/rust-lang/const-eval/issues/20

```rust
macro_rules! langid {
    ($langid:literal) => { ... };
}
```



## icu_locale_core::locale

*Declarative Macro*

A macro allowing for compile-time construction of valid [`Locale`]s.

The macro will perform syntax normalization of the tag.

# Examples

```
use icu::locale::{Locale, locale};

const DE_AT: Locale = locale!("de-at");

let de_at: Locale = "de-at".parse().unwrap();

assert_eq!(DE_AT, de_at);
```

*Note*: The macro cannot produce locales with more than one variant or multiple extensions
(only single keyword unicode extension is supported) due to const
limitations (see [`Heap Allocations in Constants`]):

```compile_fail,E0080
icu::locale::locale!("sl-IT-rozaj-biske-1994");
```
Use runtime parsing instead:
```
"sl-IT-rozaj-biske-1994"
    .parse::<icu::locale::Locale>()
    .unwrap();
```

Locales with multiple keys are not supported
```compile_fail,E0080
icu::locale::locale!("th-TH-u-ca-buddhist-nu-thai");
```
Use runtime parsing instead:
```
"th-TH-u-ca-buddhist-nu-thai"
    .parse::<icu::locale::Locale>()
    .unwrap();
```

Locales with attributes are not supported
```compile_fail,E0080
icu::locale::locale!("en-US-u-foobar-ca-buddhist");
```
Use runtime parsing instead:
```
"en-US-u-foobar-ca-buddhist"
    .parse::<icu::locale::Locale>()
    .unwrap();
```

Locales with single key but multiple types are not supported
```compile_fail,E0080
icu::locale::locale!("en-US-u-ca-islamic-umalqura");
```
Use runtime parsing instead:
```
"en-US-u-ca-islamic-umalqura"
    .parse::<icu::locale::Locale>()
    .unwrap();
```
[`Locale`]: crate::Locale
[`Heap Allocations in Constants`]: https://github.com/rust-lang/const-eval/issues/20

```rust
macro_rules! locale {
    ($locale:literal) => { ... };
}
```



## Module: preferences

This API provides necessary functionality for building user preferences structs.

It includes the ability to merge information between the struct and a [`Locale`],
facilitating the resolution of attributes against default values.

Preferences struct serve as a composable argument to `ICU4X` constructors, allowing
for ergonomic merging between information encoded in multiple sets of user inputs:
Locale, application preferences and operating system preferences.

The crate is intended primarily to be used by components constructors to normalize the format
of ingesting preferences across all of `ICU4X`.

# Preferences vs Options

ICU4X introduces a separation between two classes of parameters that are used
to adjust the behavior of a component.

`Preferences` represent the user-driven preferences on how the given user wants the internationalization
to behave. Those are items like language, script, calendar and numbering systems etc.

`Options` represent the developer-driven adjustments that affect how given information is presented
based on the requirements of the application like available space or intended tone.

# Options Division

The `Options` themselves are also divided into options that are affecting data slicing, and ones that don't.
This is necessary to allow for DCE and FFI to produce minimal outputs avoiding loading unnecessary data that
is never to be used by a given component.
The result is that some option keys affect specialized constructors such as `try_new_short`, `try_new_long`, which
result in data provider loading only data necessary to format short or long values respectively.
For options that are not affecting data slicing, an `Options` struct is provided that the developer
can fill with selected key values, or use the defaults.

# Preferences Merging

In traditional internationalization APIs, the argument passed to constructors is a locale.
ICU4X changes this paradigm by accepting a `Preferences`, which can be extracted from a [`Locale`] and combined with
other `Preferences`s provided by the environment.

This approach makes it easy for developers to write code that takes just a locale, as in other systems,
as well as handle more sophisticated cases where the application may receive, for example, a locale,
a set of internationalization preferences specified within the application,
and a third set extracted from the operating system's preferences.

# ECMA-402 vs ICU4X

The result of the two paradigm shifts presented above is that the way constructors work is different.

## ECMA-402
```ignore
let locale = new Locale("en-US-u-hc-h12");
let options = {
  hourCycle: "h24", // user preference
  timeStyle: "long", // developer option
};

let dtf = new DateTimeFormat(locale, options);
```

## ICU4X
```ignore
let loc = locale!("en-US-u-hc-h12");
let prefs = DateTimeFormatterPreferences {
    hour_cycle: HourCycle::H23,
};
let options = DateTimeFormatterOptions {
    time_style: TimeStyle::Long,
};

let mut combined_prefs = DateTimeFormatterPreferences::from(loc);
combined_prefs.extend(prefs);

let dtf = DateTimeFormatter::try_new(combined_prefs, options);
```

This architecture allows for flexible composition of user and developer settings
sourced from different locations in custom ways based on the needs of each deployment.

Below are some examples of how the `Preferences` model can be used in different setups.

# Examples

```
use icu::locale::preferences::{
  define_preferences,
  extensions::unicode::keywords::HourCycle,
};
use icu::locale::locale;

# fn get_data_locale_from_prefs(input: ExampleComponentPreferences) -> icu::locale::DataLocale { icu::locale::DataLocale::default() }
# fn load_data(locale: icu::locale::DataLocale) -> MyData { MyData {} }
# struct MyData {}
define_preferences!(
    /// Name of the preferences struct
    [Copy]
    ExampleComponentPreferences,
    {
        /// A preference relevant to the component
        hour_cycle: HourCycle
    }
);

pub struct ExampleComponent {
    data: MyData,
}

impl ExampleComponent {
    pub fn new(prefs: ExampleComponentPreferences) -> Self {
        let locale = get_data_locale_from_prefs(prefs);
        let data = load_data(locale);

        Self { data }
    }
}
```

Now we can use that component in multiple different ways,

## Scenario 1: Use Locale as the only input
```
# use icu::locale::preferences::{
#   define_preferences,
#   extensions::unicode::keywords::HourCycle,
# };
# use icu::locale::locale;
# struct DataLocale;
# fn get_data_locale_from_prefs(input: ExampleComponentPreferences) -> DataLocale { DataLocale }
# fn load_data(locale: DataLocale) -> MyData { MyData {} }
# struct MyData {}
# define_preferences!(
#     /// Name of the preferences struct
#     [Copy]
#     ExampleComponentPreferences,
#     {
#         /// A preference relevant to the component
#         hour_cycle: HourCycle
#     }
# );
#
# pub struct ExampleComponent {
#     data: MyData,
# }
# impl ExampleComponent {
#     pub fn new(prefs: ExampleComponentPreferences) -> Self {
#         let locale = get_data_locale_from_prefs(prefs);
#         let data = load_data(locale);
#
#         Self { data }
#     }
# }
let loc = locale!("en-US-u-hc-h23");
let tf = ExampleComponent::new(loc.into());
```

## Scenario 2: Compose Preferences and Locale
```
# use icu::locale::preferences::{
#   define_preferences,
#   extensions::unicode::keywords::HourCycle,
# };
# use icu::locale::locale;
# struct DataLocale;
# fn get_data_locale_from_prefs(input: ExampleComponentPreferences) -> DataLocale { DataLocale }
# fn load_data(locale: DataLocale) -> MyData { MyData {} }
# struct MyData {}
# define_preferences!(
#     /// Name of the preferences struct
#     [Copy]
#     ExampleComponentPreferences,
#     {
#         /// A preference relevant to the component
#         hour_cycle: HourCycle
#     }
# );
#
# pub struct ExampleComponent {
#     data: MyData,
# }
# impl ExampleComponent {
#     pub fn new(prefs: ExampleComponentPreferences) -> Self {
#         let locale = get_data_locale_from_prefs(prefs);
#         let data = load_data(locale);
#
#         Self { data }
#     }
# }
let loc = locale!("en-US-u-hc-h23");
let app_prefs = ExampleComponentPreferences {
    hour_cycle: Some(HourCycle::H12),
    ..Default::default()
};

let mut combined_prefs = ExampleComponentPreferences::from(loc);
combined_prefs.extend(app_prefs);

// HourCycle is set from the prefs bag and override the value from the locale
assert_eq!(combined_prefs.hour_cycle, Some(HourCycle::H12));

let tf = ExampleComponent::new(combined_prefs);
```

## Scenario 3: Merge Preferences from Locale, OS, and Application
```
# use icu::locale::preferences::{
#   define_preferences,
#   extensions::unicode::keywords::HourCycle,
# };
# use icu::locale::locale;
# struct DataLocale;
# fn get_data_locale_from_prefs(input: ExampleComponentPreferences) -> DataLocale { DataLocale }
# fn load_data(locale: DataLocale) -> MyData { MyData {} }
# struct MyData {}
# define_preferences!(
#     /// Name of the preferences struct
#     [Copy]
#     ExampleComponentPreferences,
#     {
#         /// A preference relevant to the component
#         hour_cycle: HourCycle
#     }
# );
#
# pub struct ExampleComponent {
#     data: MyData,
# }
# impl ExampleComponent {
#     pub fn new(prefs: ExampleComponentPreferences) -> Self {
#         let locale = get_data_locale_from_prefs(prefs);
#         let data = load_data(locale);
#
#         Self { data }
#     }
# }
let loc = locale!("en-US");

// Simulate OS preferences
let os_prefs = ExampleComponentPreferences {
    hour_cycle: Some(HourCycle::H23),
    ..Default::default()
};

// Application does not specify hour_cycle
let app_prefs = ExampleComponentPreferences {
    hour_cycle: None,
    ..Default::default()
};

let mut combined_prefs = ExampleComponentPreferences::from(loc);
combined_prefs.extend(os_prefs);
combined_prefs.extend(app_prefs);

// HourCycle is set from the OS preferences since the application didn't specify it
assert_eq!(combined_prefs.hour_cycle, Some(HourCycle::H23));

let tf = ExampleComponent::new(combined_prefs);
```

## Scenario 4: Neither Application nor OS specify the preference
```
# use icu::locale::preferences::{
#   define_preferences,
#   extensions::unicode::keywords::HourCycle,
# };
# use icu::locale::locale;
# struct DataLocale;
# fn get_data_locale_from_prefs(input: ExampleComponentPreferences) -> DataLocale { DataLocale }
# fn load_data(locale: DataLocale) -> MyData { MyData {} }
# struct MyData {}
# define_preferences!(
#     /// Name of the preferences struct
#     [Copy]
#     ExampleComponentPreferences,
#     {
#         /// A preference relevant to the component
#         hour_cycle: HourCycle
#     }
# );
#
# pub struct ExampleComponent {
#     data: MyData,
# }
# impl ExampleComponent {
#     pub fn new(prefs: ExampleComponentPreferences) -> Self {
#         let locale = get_data_locale_from_prefs(prefs);
#         let data = load_data(locale);
#
#         Self { data }
#     }
# }
let loc = locale!("en-US-u-hc-h23");

// Simulate OS preferences
let os_prefs = ExampleComponentPreferences::default(); // OS does not specify hour_cycle
let app_prefs = ExampleComponentPreferences::default(); // Application does not specify hour_cycle

let mut combined_prefs = ExampleComponentPreferences::from(loc);
combined_prefs.extend(os_prefs);
combined_prefs.extend(app_prefs);

// HourCycle is taken from the locale
assert_eq!(combined_prefs.hour_cycle, Some(HourCycle::H23));

let tf = ExampleComponent::new(combined_prefs);
```

[`ICU4X`]: ../icu/index.html
[`Locale`]: crate::Locale



## Module: subtags

Language Identifier and Locale contains a set of subtags
which represent different fields of the structure.

* [`Language`] is the only mandatory field, which when empty,
  takes the value `und`.
* [`Script`] is an optional field representing the written script used by the locale.
* [`Region`] is the region used by the locale.
* [`Variants`] is a list of optional [`Variant`] subtags containing information about the
  variant adjustments used by the locale.

Subtags can be used in isolation, and all basic operations such as parsing, syntax normalization
and serialization are supported on each individual subtag, but most commonly
they are used to construct a [`LanguageIdentifier`] instance.

[`Variants`] is a special structure which contains a list of [`Variant`] subtags.
It is wrapped around to allow for sorting and deduplication of variants, which
is one of the required steps of language identifier and locale syntax normalization.

# Examples

```
use icu::locale::subtags::{Language, Region, Script, Variant};

let language: Language =
    "en".parse().expect("Failed to parse a language subtag.");
let script: Script =
    "arab".parse().expect("Failed to parse a script subtag.");
let region: Region =
    "cn".parse().expect("Failed to parse a region subtag.");
let variant: Variant =
    "MacOS".parse().expect("Failed to parse a variant subtag.");

assert_eq!(language.as_str(), "en");
assert_eq!(script.as_str(), "Arab");
assert_eq!(region.as_str(), "CN");
assert_eq!(variant.as_str(), "macos");
```

`Notice`: The subtags are normalized on parsing. That means
that all operations work on a normalized version of the subtag
and serialization is very cheap.

[`LanguageIdentifier`]: super::LanguageIdentifier



## Module: zerovec

Documentation on zero-copy deserialization of locale types.

[`Locale`] and [`LanguageIdentifier`] are highly structured types that cannot be directly
stored in a zero-copy data structure, such as those provided by the [`zerovec`](crate::zerovec) module.
This page explains how to indirectly store these types in a [`zerovec`](crate::zerovec).

There are two main use cases, which have different solutions:

1. **Lookup:** You need to locate a locale in a zero-copy vector, such as when querying a map.
2. **Obtain:** You have a locale stored in a zero-copy vector, and you need to obtain a proper
   [`Locale`] or [`LanguageIdentifier`] for use elsewhere in your program.

# Lookup

To perform lookup, store the stringified locale in a canonical BCP-47 form as a byte array,
and then use [`Locale::strict_cmp()`] to perform an efficient, zero-allocation lookup.

To produce more human-readable serialized output, you can use `PotentialUtf8`.

```
use icu::locale::Locale;
use potential_utf::PotentialUtf8;
use zerovec::ZeroMap;

// ZeroMap from locales to integers
let data: &[(&PotentialUtf8, u32)] = &[
    ("de-DE-u-hc-h12".into(), 5),
    ("en-US-u-ca-buddhist".into(), 10),
    ("my-MM".into(), 15),
    ("sr-Cyrl-ME".into(), 20),
    ("zh-TW".into(), 25),
];
let zm: ZeroMap<PotentialUtf8, u32> = data.iter().copied().collect();

// Get the value associated with a locale
let loc: Locale = "en-US-u-ca-buddhist".parse().unwrap();
let value = zm.get_copied_by(|uvstr| loc.strict_cmp(uvstr).reverse());
assert_eq!(value, Some(10));
```

# Obtain

Obtaining a [`Locale`] or [`LanguageIdentifier`] is not generally a zero-copy operation, since
both of these types may require memory allocation. If possible, architect your code such that
you do not need to obtain a structured type.

If you need the structured type, such as if you need to manipulate it in some way, there are two
options: storing subtags, and storing a string for parsing.

## Storing Subtags

If the data being stored only contains a limited number of subtags, you can store them as a
tuple, and then construct the [`LanguageIdentifier`] externally.

```
use icu::locale::LanguageIdentifier;
use icu::locale::subtags::{Language, Region, Script};
use icu::locale::{
    langid,
    subtags::{language, region, script},
};
use zerovec::ZeroMap;

// ZeroMap from integer to LSR (language-script-region)
let zm: ZeroMap<u32, (Language, Option<Script>, Option<Region>)> = [
    (5, (language!("de"), None, Some(region!("DE")))),
    (10, (language!("en"), None, Some(region!("US")))),
    (15, (language!("my"), None, Some(region!("MM")))),
    (
        20,
        (language!("sr"), Some(script!("Cyrl")), Some(region!("ME"))),
    ),
    (25, (language!("zh"), None, Some(region!("TW")))),
]
.into_iter()
.collect();

// Construct a LanguageIdentifier from a tuple entry
let lid: LanguageIdentifier =
    zm.get_copied(&25).expect("element is present").into();

assert_eq!(lid, langid!("zh-TW"));
```

## Storing Strings

If it is necessary to store and obtain an arbitrary locale, it is currently recommended to
store a BCP-47 string and parse it when needed.

Since the string is stored in an unparsed state, it is not safe to `unwrap` the result from
`Locale::try_from_utf8()`. See [icu4x#831](https://github.com/unicode-org/icu4x/issues/831)
for a discussion on potential data models that could ensure that the locale is valid during
deserialization.

As above, to produce more human-readable serialized output, you can use `PotentialUtf8`.

```
use icu::locale::Locale;
use icu::locale::locale;
use potential_utf::PotentialUtf8;
use zerovec::ZeroMap;

// ZeroMap from integer to locale string
let data: &[(u32, &PotentialUtf8)] = &[
    (5, "de-DE-u-hc-h12".into()),
    (10, "en-US-u-ca-buddhist".into()),
    (15, "my-MM".into()),
    (20, "sr-Cyrl-ME".into()),
    (25, "zh-TW".into()),
    (30, "INVALID".into()),
];
let zm: ZeroMap<u32, PotentialUtf8> = data.iter().copied().collect();

// Construct a Locale by parsing the string.
let value = zm.get(&25).expect("element is present");
let loc = Locale::try_from_utf8(value);
assert_eq!(loc, Ok(locale!("zh-TW")));

// Invalid entries are fallible
let err_value = zm.get(&30).expect("element is present");
let err_loc = Locale::try_from_utf8(err_value);
assert!(err_loc.is_err());
```

[`Locale`]: crate::Locale
[`Locale::strict_cmp()`]: crate::Locale::strict_cmp()
[`LanguageIdentifier`]: crate::LanguageIdentifier



