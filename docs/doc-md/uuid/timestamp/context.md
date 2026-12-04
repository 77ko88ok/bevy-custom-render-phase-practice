**uuid > timestamp > context**

# Module: timestamp::context

## Contents

**Structs**

- [`NoContext`](#nocontext) - An empty counter that will always return the value `0`.

---

## uuid::timestamp::context::NoContext

*Struct*

An empty counter that will always return the value `0`.

This type can be used when constructing version 7 UUIDs. When used to
construct a version 7 UUID, the entire counter segment of the UUID will be
filled with a random value. This type does not maintain ordering of UUIDs
within a millisecond but is efficient.

This type should not be used when constructing version 1 or version 6 UUIDs.
When used to construct a version 1 or version 6 UUID, the counter
segment will remain zero.

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **ClockSequence**
  - `fn generate_sequence(self: &Self, _seconds: u64, _nanos: u32) -> <Self as >::Output`
  - `fn usable_bits(self: &Self) -> usize`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



