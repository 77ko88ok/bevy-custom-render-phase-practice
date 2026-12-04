**toml_datetime > datetime**

# Module: datetime

## Contents

**Structs**

- [`Date`](#date) - A parsed TOML date value
- [`Datetime`](#datetime) - A parsed TOML datetime value
- [`DatetimeParseError`](#datetimeparseerror) - Error returned from parsing a `Datetime` in the `FromStr` implementation.
- [`Time`](#time) - A parsed TOML time value

**Enums**

- [`Offset`](#offset) - A parsed TOML time offset

---

## toml_datetime::datetime::Date

*Struct*

A parsed TOML date value

May be part of a [`Datetime`]. Alone, `Date` corresponds to a [Local Date].
From the TOML v1.0.0 spec:

> If you include only the date portion of an RFC 3339 formatted date-time,
> it will represent that entire day without any relation to an offset or
> timezone.
>
> ```toml
> ld1 = 1979-05-27
> ```

[Local Date]: https://toml.io/en/v1.0.0#local-date

**Fields:**
- `year: u16` - Year: four digits
- `month: u8` - Month: 1 to 12
- `day: u8` - Day: 1 to {28, 29, 30, 31} (based on month/year)

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## toml_datetime::datetime::Datetime

*Struct*

A parsed TOML datetime value

This structure is intended to represent the datetime primitive type that can
be encoded into TOML documents. This type is a parsed version that contains
all metadata internally.

Currently this type is intentionally conservative and only supports
`to_string` as an accessor. Over time though it's intended that it'll grow
more support!

Note that if you're using `Deserialize` to deserialize a TOML document, you
can use this as a placeholder for where you're expecting a datetime to be
specified.

Also note though that while this type implements `Serialize` and
`Deserialize` it's only recommended to use this type with the TOML format,
otherwise encoded in other formats it may look a little odd.

Depending on how the option values are used, this struct will correspond
with one of the following four datetimes from the [TOML v1.0.0 spec]:

| `date`    | `time`    | `offset`  | TOML type          |
| --------- | --------- | --------- | ------------------ |
| `Some(_)` | `Some(_)` | `Some(_)` | [Offset Date-Time] |
| `Some(_)` | `Some(_)` | `None`    | [Local Date-Time]  |
| `Some(_)` | `None`    | `None`    | [Local Date]       |
| `None`    | `Some(_)` | `None`    | [Local Time]       |

**1. Offset Date-Time**: If all the optional values are used, `Datetime`
corresponds to an [Offset Date-Time]. From the TOML v1.0.0 spec:

> To unambiguously represent a specific instant in time, you may use an
> RFC 3339 formatted date-time with offset.
>
> ```toml
> odt1 = 1979-05-27T07:32:00Z
> odt2 = 1979-05-27T00:32:00-07:00
> odt3 = 1979-05-27T00:32:00.999999-07:00
> ```
>
> For the sake of readability, you may replace the T delimiter between date
> and time with a space character (as permitted by RFC 3339 section 5.6).
>
> ```toml
> odt4 = 1979-05-27 07:32:00Z
> ```

**2. Local Date-Time**: If `date` and `time` are given but `offset` is
`None`, `Datetime` corresponds to a [Local Date-Time]. From the spec:

> If you omit the offset from an RFC 3339 formatted date-time, it will
> represent the given date-time without any relation to an offset or
> timezone. It cannot be converted to an instant in time without additional
> information. Conversion to an instant, if required, is implementation-
> specific.
>
> ```toml
> ldt1 = 1979-05-27T07:32:00
> ldt2 = 1979-05-27T00:32:00.999999
> ```

**3. Local Date**: If only `date` is given, `Datetime` corresponds to a
[Local Date]; see the docs for [`Date`].

**4. Local Time**: If only `time` is given, `Datetime` corresponds to a
[Local Time]; see the docs for [`Time`].

[TOML v1.0.0 spec]: https://toml.io/en/v1.0.0
[Offset Date-Time]: https://toml.io/en/v1.0.0#offset-date-time
[Local Date-Time]: https://toml.io/en/v1.0.0#local-date-time
[Local Date]: https://toml.io/en/v1.0.0#local-date
[Local Time]: https://toml.io/en/v1.0.0#local-time

**Fields:**
- `date: Option<Date>` - Optional date.
- `time: Option<Time>` - Optional time.
- `offset: Option<Offset>` - Optional offset.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(other: Time) -> Self`
- **From**
  - `fn from(other: Date) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **FromStr**
  - `fn from_str(date: &str) -> Result<Self, DatetimeParseError>`



## toml_datetime::datetime::DatetimeParseError

*Struct*

Error returned from parsing a `Datetime` in the `FromStr` implementation.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## toml_datetime::datetime::Offset

*Enum*

A parsed TOML time offset


**Variants:**
- `Z` - > A suffix which, when applied to a time, denotes a UTC offset of 00:00;
- `Custom{ minutes: i16 }` - Offset between local time and UTC

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## toml_datetime::datetime::Time

*Struct*

A parsed TOML time value

May be part of a [`Datetime`]. Alone, `Time` corresponds to a [Local Time].
From the TOML v1.0.0 spec:

> If you include only the time portion of an RFC 3339 formatted date-time,
> it will represent that time of day without any relation to a specific
> day or any offset or timezone.
>
> ```toml
> lt1 = 07:32:00
> lt2 = 00:32:00.999999
> ```
>
> Millisecond precision is required. Further precision of fractional
> seconds is implementation-specific. If the value contains greater
> precision than the implementation can support, the additional precision
> must be truncated, not rounded.

[Local Time]: https://toml.io/en/v1.0.0#local-time

**Fields:**
- `hour: u8` - Hour: 0 to 23
- `minute: u8` - Minute: 0 to 59
- `second: Option<u8>` - Second: 0 to {58, 59, 60} (based on leap second rules)
- `nanosecond: Option<u32>` - Nanosecond: 0 to `999_999_999`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



