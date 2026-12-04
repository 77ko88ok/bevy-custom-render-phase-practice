**uuid > timestamp > context > std_support**

# Module: timestamp::context::std_support

## Contents

**Structs**

- [`ThreadLocalContext`](#threadlocalcontext) - A wrapper for a context that uses thread-local storage.

---

## uuid::timestamp::context::std_support::ThreadLocalContext

*Struct*

A wrapper for a context that uses thread-local storage.

**Generic Parameters:**
- C

**Tuple Struct**: `()`

**Methods:**

- `fn new(local_key: &'static LocalKey<C>) -> Self` - Wrap a thread-local container with a context.

**Trait Implementations:**

- **ClockSequence**
  - `fn generate_sequence(self: &Self, seconds: u64, subsec_nanos: u32) -> <Self as >::Output`
  - `fn generate_timestamp_sequence(self: &Self, seconds: u64, subsec_nanos: u32) -> (<Self as >::Output, u64, u32)`
  - `fn usable_bits(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



