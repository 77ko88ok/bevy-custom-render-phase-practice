**wgpu_core > command > timestamp_writes**

# Module: command::timestamp_writes

## Contents

**Structs**

- [`PassTimestampWrites`](#passtimestampwrites) - Describes the writing of timestamp values in a render or compute pass.

---

## wgpu_core::command::timestamp_writes::PassTimestampWrites

*Struct*

Describes the writing of timestamp values in a render or compute pass.

**Generic Parameters:**
- QS

**Fields:**
- `query_set: QS` - The query set to write the timestamps to.
- `beginning_of_pass_write_index: Option<u32>` - The index of the query set at which a start timestamp of this pass is written, if any.
- `end_of_pass_write_index: Option<u32>` - The index of the query set at which an end timestamp of this pass is written, if any.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



