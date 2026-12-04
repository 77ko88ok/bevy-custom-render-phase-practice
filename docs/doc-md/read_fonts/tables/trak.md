**read_fonts > tables > trak**

# Module: tables::trak

## Contents

**Structs**

- [`TrackData`](#trackdata) - The tracking data table.
- [`TrackTableEntry`](#tracktableentry) - Single entry in a tracking table.
- [`Trak`](#trak) - The [tracking (trak)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6trak.html) table.

---

## read_fonts::tables::trak::TrackData

*Struct*

The tracking data table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn n_tracks(self: &Self) -> u16` - Number of separate tracks included in this table.
- `fn n_sizes(self: &Self) -> u16` - Number of point sizes included in this table.
- `fn size_table_offset(self: &Self) -> u32` - Offset from the start of the tracking table to the start of the size subtable.
- `fn track_table(self: &Self) -> &'a [TrackTableEntry]` - Array of TrackTableEntry records.
- `fn n_tracks_byte_range(self: &Self) -> Range<usize>`
- `fn n_sizes_byte_range(self: &Self) -> Range<usize>`
- `fn size_table_offset_byte_range(self: &Self) -> Range<usize>`
- `fn track_table_byte_range(self: &Self) -> Range<usize>`
- `fn size_table(self: &Self, offset_data: FontData<'a>) -> Result<&'a [BigEndian<Fixed>], ReadError>` - Returns the size table for this set of tracking data.

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::trak::TrackTableEntry

*Struct*

Single entry in a tracking table.

**Fields:**
- `track: BigEndian<Fixed>` - Track value for this record.
- `name_index: BigEndian<NameId>` - The 'name' table index for this track (a short word or phrase like \"loose\" or \"very tight\"). NameIndex has a value greater than 255 and less than 32768.
- `offset: BigEndian<u16>` - Offset from the start of the tracking table to per-size tracking values for this track.

**Methods:**

- `fn track(self: &Self) -> Fixed` - Track value for this record.
- `fn name_index(self: &Self) -> NameId` - The 'name' table index for this track (a short word or phrase like \"loose\" or \"very tight\"). NameIndex has a value greater than 255 and less than 32768.
- `fn offset(self: &Self) -> u16` - Offset from the start of the tracking table to per-size tracking values for this track.
- `fn per_size_values<'a>(self: &Self, offset_data: FontData<'a>, n_sizes: u16) -> Result<&'a [BigEndian<i16>], ReadError>` - Returns the list of per-size tracking values for this entry.

**Traits:** AnyBitPattern, FixedSize, Copy, Eq, Zeroable

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## read_fonts::tables::trak::Trak

*Struct*

The [tracking (trak)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6trak.html) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Version number of the tracking table (0x00010000 for the current version).
- `fn format(self: &Self) -> u16` - Format of the tracking table (set to 0).
- `fn horiz_offset(self: &Self) -> Nullable<Offset16>` - Offset from start of tracking table to TrackData for horizontal text (or 0 if none).
- `fn horiz(self: &Self) -> Option<Result<TrackData<'a>, ReadError>>` - Attempt to resolve [`horiz_offset`][Self::horiz_offset].
- `fn vert_offset(self: &Self) -> Nullable<Offset16>` - Offset from start of tracking table to TrackData for vertical text (or 0 if none).
- `fn vert(self: &Self) -> Option<Result<TrackData<'a>, ReadError>>` - Attempt to resolve [`vert_offset`][Self::vert_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn horiz_offset_byte_range(self: &Self) -> Range<usize>`
- `fn vert_offset_byte_range(self: &Self) -> Range<usize>`
- `fn reserved_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



