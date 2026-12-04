**icu_locale_core > preferences > extensions > unicode > keywords > calendar**

# Module: preferences::extensions::unicode::keywords::calendar

## Contents

**Enums**

- [`CalendarAlgorithm`](#calendaralgorithm) - A Unicode Calendar Identifier defines a type of calendar.
- [`HijriCalendarAlgorithm`](#hijricalendaralgorithm) - Hijri Calendar sub-type

---

## icu_locale_core::preferences::extensions::unicode::keywords::calendar::CalendarAlgorithm

*Enum*

A Unicode Calendar Identifier defines a type of calendar.

This selects calendar-specific data within a locale used for formatting and parsing,
such as date/time symbols and patterns; it also selects supplemental calendarData used
for calendrical calculations. The value can affect the computation of the first day of the week.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeCalendarIdentifier).

**Variants:**
- `Buddhist` - Thai Buddhist calendar (same as Gregorian except for the year)
- `Chinese` - Traditional Chinese calendar
- `Coptic` - Coptic calendar
- `Dangi` - Traditional Korean calendar
- `Ethioaa` - Ethiopic calendar, Amete Alem (epoch approx. 5493 B.C.E)
- `Ethiopic` - Ethiopic calendar, Amete Mihret (epoch approx, 8 C.E.)
- `Gregory` - Gregorian calendar
- `Hebrew` - Traditional Hebrew calendar
- `Indian` - Indian calendar
- `Hijri(Option<HijriCalendarAlgorithm>)` - Hijri calendar
- `Iso8601` - ISO calendar (Gregorian calendar using the ISO 8601 calendar week rules)
- `Japanese` - Japanese Imperial calendar
- `Persian` - Persian calendar
- `Roc` - Republic of China calendar

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(value: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_locale_core::preferences::extensions::unicode::keywords::calendar::HijriCalendarAlgorithm

*Enum*

Hijri Calendar sub-type

The list is based on [`CLDR Calendars`](https://github.com/unicode-org/cldr/blob/main/common/bcp47/calendar.xml)

**Variants:**
- `Umalqura` - Hijri calendar, Umm al-Qura
- `Tbla` - Hijri calendar, tabular (intercalary years \[2,5,7,10,13,16,18,21,24,26,29] - astronomical epoch)
- `Civil` - Hijri calendar, tabular (intercalary years \[2,5,7,10,13,16,18,21,24,26,29] - civil epoch)
- `Rgsa` - Hijri calendar, Saudi Arabia sighting

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



