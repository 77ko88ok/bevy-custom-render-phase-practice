**icu_locale_fallback**

# Module: icu_locale_fallback

## Contents

**Modules**

- [`provider`](#provider) - 🚧 \[Unstable\] Data provider struct definitions for this ICU4X component.

**Structs**

- [`LocaleFallbackIterator`](#localefallbackiterator) - Iteration type for locale fallback operations.
- [`LocaleFallbacker`](#localefallbacker) - Implements the algorithm defined in *[UTS #35: Locale Inheritance and Matching]*.
- [`LocaleFallbackerBorrowed`](#localefallbackerborrowed) - Borrowed version of [`LocaleFallbacker`].
- [`LocaleFallbackerWithConfig`](#localefallbackerwithconfig) - A [`LocaleFallbackerBorrowed`] with an associated [`LocaleFallbackConfig`].

---

## icu_locale_fallback::LocaleFallbackIterator

*Struct*

Iteration type for locale fallback operations.

Because the `Iterator` trait does not allow items to borrow from the iterator, this class does
not implement that trait. Instead, use `.step()` and `.get()`.

**Generic Parameters:**
- 'a

**Methods:**

- `fn get(self: &Self) -> &DataLocale` - Borrows the current [`DataLocale`] under fallback.
- `fn take(self: Self) -> DataLocale` - Takes the current [`DataLocale`] under fallback.
- `fn step(self: & mut Self) -> & mut Self` - Performs one step of the locale fallback algorithm.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_locale_fallback::LocaleFallbacker

*Struct*

Implements the algorithm defined in *[UTS #35: Locale Inheritance and Matching]*.

Note that this implementation performs some additional steps compared to the *UTS #35*
algorithm. See *[the design doc]* for a detailed description and [#2243](
https://github.com/unicode-org/icu4x/issues/2243) to track alignment with *UTS #35*.

While the first element produced here is *usually* the input locale,
the fallback iterator normalizes the input locale first, which may strip implied subtags.

If running fallback in a loop, use [`DataLocale::is_unknown()`] to break from the loop.

# Examples

```
use icu::locale::fallback::LocaleFallbacker;
use icu::locale::locale;

// Set up a LocaleFallbacker with data.
let fallbacker = LocaleFallbacker::new();

// Create a LocaleFallbackerIterator with a default configuration.
// By default, uses language priority.
let mut fallback_iterator = fallbacker
    .for_config(Default::default())
    .fallback_for(locale!("hi-Latn-IN").into());

// Run the algorithm and check the results.
assert_eq!(fallback_iterator.get(), &locale!("hi-Latn-IN").into());
fallback_iterator.step();
assert_eq!(fallback_iterator.get(), &locale!("hi-Latn").into());
fallback_iterator.step();
assert_eq!(fallback_iterator.get(), &locale!("en-IN").into());
fallback_iterator.step();
assert_eq!(fallback_iterator.get(), &locale!("en-001").into());
fallback_iterator.step();
assert_eq!(fallback_iterator.get(), &locale!("en").into());
fallback_iterator.step();
assert_eq!(fallback_iterator.get(), &locale!("und").into());
```

`zh-Hans` normalizes to `zh` because `Hans` is the default script for `zh`:

```
use icu::locale::fallback::LocaleFallbacker;
use icu::locale::locale;

// Set up a LocaleFallbacker with data.
let fallbacker = LocaleFallbacker::new();

let mut fallback_iterator = fallbacker
    .for_config(Default::default())
    .fallback_for(locale!("zh-Hans").into());

// The origin "zh-Hans" is normalized to "zh" because Hans is the default script.
assert_eq!(fallback_iterator.get(), &locale!("zh").into());
fallback_iterator.step();
assert_eq!(fallback_iterator.get(), &locale!("und").into());
```

[UTS #35: Locale Inheritance and Matching]: https://www.unicode.org/reports/tr35/#Locale_Inheritance
[the design doc]: https://docs.google.com/document/d/1Mp7EUyl-sFh_HZYgyeVwj88vJGpCBIWxzlCwGgLCDwM/edit

**Methods:**

- `fn new<'a>() -> LocaleFallbackerBorrowed<'a>` - Creates a [`LocaleFallbacker`] with compiled fallback data (likely subtags and parent locales).
- `fn try_new_unstable<P>(provider: &P) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].
- `fn new_without_data() -> Self` - Creates a [`LocaleFallbacker`] without fallback data. Using this constructor may result in
- `fn for_config(self: &Self, config: LocaleFallbackConfig) -> LocaleFallbackerWithConfig` - Associates a configuration with this fallbacker.
- `fn as_borrowed(self: &Self) -> LocaleFallbackerBorrowed` - Creates a borrowed version of this fallbacker for performance.

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_locale_fallback::LocaleFallbackerBorrowed

*Struct*

Borrowed version of [`LocaleFallbacker`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn new() -> Self` - Creates a [`LocaleFallbackerBorrowed`] with compiled fallback data (likely subtags and parent locales).
- `fn static_to_owned(self: Self) -> LocaleFallbacker` - Cheaply converts a [`LocaleFallbackerBorrowed<'static>`] into a [`LocaleFallbacker`].
- `fn for_config(self: Self, config: LocaleFallbackConfig) -> LocaleFallbackerWithConfig<'a>` - Associates a configuration with this fallbacker.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_locale_fallback::LocaleFallbackerWithConfig

*Struct*

A [`LocaleFallbackerBorrowed`] with an associated [`LocaleFallbackConfig`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn fallback_for(self: &Self, locale: DataLocale) -> LocaleFallbackIterator<'a>` - Creates an iterator based on a [`DataLocale`].
- `fn config(self: &Self) -> LocaleFallbackConfig` - Returns this fallbacker's configuration.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: provider

🚧 \[Unstable\] Data provider struct definitions for this ICU4X component.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

Read more about data providers: [`icu_provider`]



