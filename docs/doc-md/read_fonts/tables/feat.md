**read_fonts > tables > feat**

# Module: tables::feat

## Contents

**Structs**

- [`Feat`](#feat) - The [feature name](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6feat.html) table.
- [`FeatureName`](#featurename) - Type, flags and names for a feature.
- [`SettingName`](#settingname) - Associates a setting with a name identifier.
- [`SettingNameArray`](#settingnamearray)

---

## read_fonts::tables::feat::Feat

*Struct*

The [feature name](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6feat.html) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn find(self: &Self, feature: u16) -> Option<FeatureName>` - Returns the name for the given feature code.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Version number of the feature name table (0x00010000 for the current
- `fn feature_name_count(self: &Self) -> u16` - The number of entries in the feature name array.
- `fn names(self: &Self) -> &'a [FeatureName]` - The feature name array, sorted by feature type.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn feature_name_count_byte_range(self: &Self) -> Range<usize>`
- `fn _reserved1_byte_range(self: &Self) -> Range<usize>`
- `fn _reserved2_byte_range(self: &Self) -> Range<usize>`
- `fn names_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::feat::FeatureName

*Struct*

Type, flags and names for a feature.

**Fields:**
- `feature: BigEndian<u16>` - Feature type.
- `n_settings: BigEndian<u16>` - The number of records in the setting name array.
- `setting_table_offset: BigEndian<Offset32>` - Offset in bytes from the beginning of this table to this feature's
- `feature_flags: BigEndian<u16>` - Flags associated with the feature type.
- `name_index: BigEndian<NameId>` - The name table index for the feature's name.

**Methods:**

- `fn feature(self: &Self) -> u16` - Feature type.
- `fn n_settings(self: &Self) -> u16` - The number of records in the setting name array.
- `fn setting_table_offset(self: &Self) -> Offset32` - Offset in bytes from the beginning of this table to this feature's
- `fn setting_table<'a>(self: &Self, data: FontData<'a>) -> Result<SettingNameArray<'a>, ReadError>` - Offset in bytes from the beginning of this table to this feature's
- `fn feature_flags(self: &Self) -> u16` - Flags associated with the feature type.
- `fn name_index(self: &Self) -> NameId` - The name table index for the feature's name.
- `fn is_exclusive(self: &Self) -> bool` - Returns true if the feature settings are mutually exclusive.
- `fn default_setting_index(self: &Self) -> u16` - Returns the index of the default setting for the feature.

**Traits:** AnyBitPattern, FixedSize, Copy, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::feat::SettingName

*Struct*

Associates a setting with a name identifier.

**Fields:**
- `setting: BigEndian<u16>` - The setting.
- `name_index: BigEndian<NameId>` - The name table index for the setting's name.

**Methods:**

- `fn setting(self: &Self) -> u16` - The setting.
- `fn name_index(self: &Self) -> NameId` - The name table index for the setting's name.

**Traits:** Copy, Eq, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## read_fonts::tables::feat::SettingNameArray

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn settings(self: &Self) -> &'a [SettingName]` - List of setting names for a feature.
- `fn settings_byte_range(self: &Self) -> Range<usize>`
- `fn read(data: FontData<'a>, n_settings: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** ReadArgs

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



