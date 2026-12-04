**read_fonts > tables > fvar > instance_record**

# Module: tables::fvar::instance_record

## Contents

**Structs**

- [`InstanceRecord`](#instancerecord) - The [InstanceRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/fvar#instancerecord)

---

## read_fonts::tables::fvar::instance_record::InstanceRecord

*Struct*

The [InstanceRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/fvar#instancerecord)

**Generic Parameters:**
- 'a

**Fields:**
- `subfamily_name_id: types::NameId` - The name ID for entries in the 'name' table that provide subfamily names for this instance.
- `flags: u16` - Reserved for future use — set to 0.
- `coordinates: &'a [types::BigEndian<types::Fixed>]` - The coordinates array for this instance.
- `post_script_name_id: Option<types::NameId>` - Optional. The name ID for entries in the 'name' table that provide PostScript names for this instance.

**Methods:**

- `fn read(data: FontData<'a>, axis_count: u16, instance_size: u16) -> Result<Self, ReadError>` - Parse an instance record with a known axis_count and instance_size

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ComputeSize**
  - `fn compute_size(args: &(u16, u16)) -> Result<usize, ReadError>`



