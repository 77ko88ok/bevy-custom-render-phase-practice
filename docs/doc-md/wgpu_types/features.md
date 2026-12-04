**wgpu_types > features**

# Module: features

## Contents

**Structs**

- [`FeatureBits`](#featurebits) - Bits from `Features` in array form
- [`Features`](#features) - Features that are not guaranteed to be supported.
- [`FeaturesWGPU`](#featureswgpu) - Features that are not guaranteed to be supported.
- [`FeaturesWebGPU`](#featureswebgpu) - Features that are not guaranteed to be supported.

---

## wgpu_types::features::FeatureBits

*Struct*

Bits from `Features` in array form

**Tuple Struct**: `([u64; 2])`

**Traits:** Eq, Copy, Bits

**Trait Implementations:**

- **BitOr**
  - `fn bitor(self: Self, other: Self) -> Self`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self`
- **Not**
  - `fn not(self: Self) -> Self`
- **WriteHex**
  - `fn write_hex<W>(self: &Self, writer: W) -> fmt::Result`
- **From**
  - `fn from(value: Features) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **ParseHex**
  - `fn parse_hex(input: &str) -> Result<Self, ParseError>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::features::Features

*Struct*

Features that are not guaranteed to be supported.

These are either part of the webgpu standard, or are extension features supported by
wgpu when targeting native.

If you want to use a feature, you need to first verify that the adapter supports
the feature. If the adapter does not support the feature, requesting a device with it enabled
will panic.

Corresponds to [WebGPU `GPUFeatureName`](
https://gpuweb.github.io/gpuweb/#enumdef-gpufeaturename).

**Fields:**
- `features_wgpu: FeaturesWGPU`
- `features_webgpu: FeaturesWebGPU`

**Methods:**

- `fn bits(self: &Self) -> FeatureBits` - Gets the set flags as a container holding an array of bits.
- `fn empty() -> Self` - Returns self with no flags set.
- `fn all() -> Self` - Returns self with all flags set.
- `fn contains(self: Self, other: Self) -> bool` - Whether all the bits set in `other` are all set in `self`
- `fn intersects(self: Self, other: Self) -> bool` - Returns whether any bit set in `self` matched any bit set in `other`.
- `fn is_empty(self: Self) -> bool` - Returns whether there is no flag set.
- `fn is_all(self: Self) -> bool` - Returns whether the struct has all flags set.
- `fn union(self: Self, other: Self) -> Self` - Bitwise or - `self | other`
- `fn intersection(self: Self, other: Self) -> Self` - Bitwise and - `self & other`
- `fn difference(self: Self, other: Self) -> Self` - Bitwise and of the complement of other - `self & !other`
- `fn symmetric_difference(self: Self, other: Self) -> Self` - Bitwise xor - `self ^ other`
- `fn complement(self: Self) -> Self` - Bitwise not - `!self`
- `fn set(self: & mut Self, other: Self, set: bool)` - Calls [`Self::insert`] if `set` is true and otherwise calls [`Self::remove`].
- `fn insert(self: & mut Self, other: Self)` - Inserts specified flag(s) into self
- `fn remove(self: & mut Self, other: Self)` - Removes specified flag(s) from self
- `fn toggle(self: & mut Self, other: Self)` - Toggles specified flag(s) in self
- `fn from_bits(bits: FeatureBits) -> Option<Self>` - Takes in [`FeatureBits`] and returns None if there are invalid bits or otherwise Self with
- `fn from_bits_truncate(bits: FeatureBits) -> Self` - Takes in [`FeatureBits`] and returns Self with only valid bits (all other bits removed)
- `fn from_bits_retain(bits: FeatureBits) -> Self` - Takes in [`FeatureBits`] and returns Self with all bits that were set without removing
- `fn from_name(name: &str) -> Option<Self>` - Takes in a bitflags flag name (in `SCREAMING_SNAKE_CASE`) and returns Self
- `fn from_internal_flags(features_wgpu: FeaturesWGPU, features_webgpu: FeaturesWebGPU) -> Self` - Combines the features from the internal flags into the entire features struct
- `fn iter(self: &Self) -> bitflags::iter::Iter<Features>` - Returns an iterator over the set flags.
- `fn iter_names(self: &Self) -> bitflags::iter::IterNames<Features>` - Returns an iterator over the set flags and their names.
- `fn as_str(self: &Self) -> Option<&'static str>` - If the argument is a single [`Features`] flag, returns the corresponding
- `fn all_webgpu_mask() -> Self` - Mask of all features which are part of the upstream WebGPU standard.
- `fn all_native_mask() -> Self` - Mask of all features that are only available when targeting native (not web).
- `fn all_experimental_mask() -> Self` - Mask of all features which are experimental.
- `fn allowed_vertex_formats_for_blas(self: &Self) -> Vec<VertexFormat>` - Vertex formats allowed for creating and building BLASes

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)`
- **Flags**
  - `fn bits(self: &Self) -> FeatureBits`
  - `fn from_bits_retain(bits: FeatureBits) -> Self`
  - `fn empty() -> Self`
  - `fn all() -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **From**
  - `fn from(features_webgpu: FeaturesWebGPU) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **From**
  - `fn from(value: FeatureBits) -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitOr**
  - `fn bitor(self: Self, other: Self) -> Self`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self`
- **From**
  - `fn from(features_wgpu: FeaturesWGPU) -> Self`
- **Not**
  - `fn not(self: Self) -> Self`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)`



## wgpu_types::features::FeaturesWGPU

*Struct*

Features that are not guaranteed to be supported.

Most of these are native-only extension features supported by wgpu only when targeting
native. A few are intended to align with a proposed WebGPU extension, and one
(`EXTERNAL_TEXTURE`) controls WebGPU-specified behavior that is not optional in the
standard, but that we don't want to make a [`crate::DownlevelFlags`] until the
implementation is more complete. For all features see [`Features`].

If you want to use a feature, you need to first verify that the adapter supports
the feature. If the adapter does not support the feature, requesting a device with it enabled
will panic.

Corresponds to [WebGPU `GPUFeatureName`](
https://gpuweb.github.io/gpuweb/#enumdef-gpufeaturename).

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u64` - Get the underlying bits value.
- `fn from_bits(bits: u64) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u64) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u64) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<FeaturesWGPU>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<FeaturesWGPU>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u64`
  - `fn from_bits_retain(bits: u64) -> FeaturesWGPU`
  - `fn all_named() -> FeaturesWGPU`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: FeaturesWGPU) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::features::FeaturesWebGPU

*Struct*

Features that are not guaranteed to be supported.

These are part of the WebGPU standard. For all features, see [`Features`].

If you want to use a feature, you need to first verify that the adapter supports
the feature. If the adapter does not support the feature, requesting a device with it enabled
will panic.

Corresponds to [WebGPU `GPUFeatureName`](
https://gpuweb.github.io/gpuweb/#enumdef-gpufeaturename).

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u64` - Get the underlying bits value.
- `fn from_bits(bits: u64) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u64) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u64) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<FeaturesWebGPU>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<FeaturesWebGPU>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: FeaturesWebGPU) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u64`
  - `fn from_bits_retain(bits: u64) -> FeaturesWebGPU`
  - `fn all_named() -> FeaturesWebGPU`



