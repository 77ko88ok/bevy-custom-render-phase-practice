**uuid > timestamp**

# Module: timestamp

## Contents

**Modules**

- [`context`](#context) - Default implementations for the [`ClockSequence`] trait.

**Structs**

- [`Timestamp`](#timestamp) - A timestamp that can be encoded into a UUID.

**Traits**

- [`ClockSequence`](#clocksequence) - A counter that can be used by versions 1 and 6 UUIDs to support

**Constants**

- [`UUID_TICKS_BETWEEN_EPOCHS`](#uuid_ticks_between_epochs) - The number of 100 nanosecond ticks between the RFC 9562 epoch

---

## uuid::timestamp::ClockSequence

*Trait*

A counter that can be used by versions 1 and 6 UUIDs to support
the uniqueness of timestamps.

# References

* [UUID Version 1 in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-5.1)
* [UUID Version 6 in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-5.6)
* [UUID Generator States in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-6.3)

**Methods:**

- `Output`: The type of sequence returned by this counter.
- `generate_sequence`: Get the next value in the sequence to feed into a timestamp.
- `generate_timestamp_sequence`: Get the next value in the sequence, potentially also adjusting the timestamp.
- `usable_bits`: The number of usable bits from the least significant bit in the result of [`ClockSequence::generate_sequence`]



## uuid::timestamp::Timestamp

*Struct*

A timestamp that can be encoded into a UUID.

This type abstracts the specific encoding, so versions 1, 6, and 7
UUIDs can both be supported through the same type, even
though they have a different representation of a timestamp.

# References

* [Timestamp Considerations in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-6.1)
* [UUID Generator States in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-6.3)

**Methods:**

- `fn now<impl Into<u128>, impl ClockSequence<Output = impl Into<u128>>>(context: impl Trait) -> Self` - Get a timestamp representing the current system time and up to a 128-bit counter.
- `fn from_gregorian_time(ticks: u64, counter: u16) -> Self` - Construct a `Timestamp` from the number of 100 nanosecond ticks since 00:00:00.00,
- `fn from_unix_time(seconds: u64, subsec_nanos: u32, counter: u128, usable_counter_bits: u8) -> Self` - Construct a `Timestamp` from a Unix timestamp and up to a 128-bit counter, as used in version 7 UUIDs.
- `fn from_unix<impl Into<u128>, impl ClockSequence<Output = impl Into<u128>>>(context: impl Trait, seconds: u64, subsec_nanos: u32) -> Self` - Construct a `Timestamp` from a Unix timestamp and up to a 128-bit counter, as used in version 7 UUIDs.
- `fn to_gregorian(self: &Self) -> (u64, u16)` - Get the value of the timestamp as the number of 100 nanosecond ticks since 00:00:00.00,
- `fn to_unix(self: &Self) -> (u64, u32)` - Get the value of the timestamp as a Unix timestamp, as used in version 7 UUIDs.

**Traits:** Eq, Copy

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(st: std::time::SystemTime) -> Result<Self, <Self as >::Error>` - Perform the conversion.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## uuid::timestamp::UUID_TICKS_BETWEEN_EPOCHS

*Constant*: `u64`

The number of 100 nanosecond ticks between the RFC 9562 epoch
(`1582-10-15 00:00:00`) and the Unix epoch (`1970-01-01 00:00:00`).



## Module: context

Default implementations for the [`ClockSequence`] trait.



