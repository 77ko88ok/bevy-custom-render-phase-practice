**read_fonts > tables > gpos > value_record**

# Module: tables::gpos::value_record

## Contents

**Structs**

- [`Value`](#value) - A fully resolved [`ValueRecord`].
- [`ValueContext`](#valuecontext) - A context for resolving [`Value`]s and [`ValueRecord`]s.
- [`ValueRecord`](#valuerecord) - A Positioning ValueRecord.

---

## read_fonts::tables::gpos::value_record::Value

*Struct*

A fully resolved [`ValueRecord`].

**Fields:**
- `format: super::ValueFormat`
- `x_placement: i16`
- `y_placement: i16`
- `x_advance: i16`
- `y_advance: i16`
- `x_placement_delta: i32`
- `y_placement_delta: i32`
- `x_advance_delta: i32`
- `y_advance_delta: i32`

**Methods:**

- `fn read(offset_data: FontData, offset: usize, format: ValueFormat, context: &ValueContext) -> Result<Self, ReadError>` - Reads a value directly from font data.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gpos::value_record::ValueContext

*Struct*

A context for resolving [`Value`]s and [`ValueRecord`]s.

In particular, this handles processing of the embedded
[`DeviceOrVariationIndex`] tables.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new() -> Self` - Creates a new value context that doesn't do any additional processing.
- `fn with_coords(self: Self, coords: &'a [F2Dot14]) -> Self` - Sets the normalized variation coordinates for this value context.
- `fn with_var_store(self: Self, var_store: Option<ItemVariationStore<'a>>) -> Self` - Sets the item variation store for this value context.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gpos::value_record::ValueRecord

*Struct*

A Positioning ValueRecord.

NOTE: we create these manually, since parsing is weird and depends on the
associated valueformat. That said, this isn't a great representation?
we could definitely do something much more in the zero-copy mode..

**Fields:**
- `x_placement: Option<types::BigEndian<i16>>`
- `y_placement: Option<types::BigEndian<i16>>`
- `x_advance: Option<types::BigEndian<i16>>`
- `y_advance: Option<types::BigEndian<i16>>`
- `x_placement_device: types::BigEndian<font_types::Nullable<types::Offset16>>`
- `y_placement_device: types::BigEndian<font_types::Nullable<types::Offset16>>`
- `x_advance_device: types::BigEndian<font_types::Nullable<types::Offset16>>`
- `y_advance_device: types::BigEndian<font_types::Nullable<types::Offset16>>`

**Methods:**

- `fn read(data: FontData, format: ValueFormat) -> Result<Self, ReadError>`
- `fn x_placement(self: &Self) -> Option<i16>`
- `fn y_placement(self: &Self) -> Option<i16>`
- `fn x_advance(self: &Self) -> Option<i16>`
- `fn y_advance(self: &Self) -> Option<i16>`
- `fn x_placement_device<'a>(self: &Self, data: FontData<'a>) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>`
- `fn y_placement_device<'a>(self: &Self, data: FontData<'a>) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>`
- `fn x_advance_device<'a>(self: &Self, data: FontData<'a>) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>`
- `fn y_advance_device<'a>(self: &Self, data: FontData<'a>) -> Option<Result<DeviceOrVariationIndex<'a>, ReadError>>`
- `fn value(self: &Self, offset_data: FontData, context: &ValueContext) -> Result<Value, ReadError>` - Returns a resolved value for the given normalized coordinates and

**Traits:** Eq, ReadArgs

**Trait Implementations:**

- **ComputeSize**
  - `fn compute_size(args: &ValueFormat) -> Result<usize, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



