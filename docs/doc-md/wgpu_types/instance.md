**wgpu_types > instance**

# Module: instance

## Contents

**Structs**

- [`InstanceDescriptor`](#instancedescriptor) - Options for creating an instance.
- [`InstanceFlags`](#instanceflags) - Instance debugging flags.
- [`MemoryBudgetThresholds`](#memorybudgetthresholds) - Memory budget thresholds used by backends to try to avoid high memory pressure situations.

**Traits**

- [`WgpuHasDisplayHandle`](#wgpuhasdisplayhandle) - A [`raw_window_handle::HasDisplayHandle`] that can be shared across threads and has no borrows.

---

## wgpu_types::instance::InstanceDescriptor

*Struct*

Options for creating an instance.

If you want to allow control of instance settings via environment variables, call any of the
`*from_env()` functions or [`InstanceDescriptor::with_env()`]. Each type within this descriptor
has its own equivalent methods, so you can select which options you want to expose to influence
from the environment.

**Fields:**
- `backends: crate::Backends` - Which [`Backends`] to enable.
- `flags: InstanceFlags` - Flags to tune the behavior of the instance.
- `memory_budget_thresholds: MemoryBudgetThresholds` - Memory budget thresholds used by some backends.
- `backend_options: crate::BackendOptions` - Options for configuring the behavior of specific backends.
- `display: Option<alloc::boxed::Box<dyn WgpuHasDisplayHandle>>` - System platform or compositor connection to connect this `Instance` to.

**Methods:**

- `fn new_without_display_handle() -> Self` - The default instance options, without display handle.
- `fn new_with_display_handle(display: alloc::boxed::Box<dyn WgpuHasDisplayHandle>) -> Self` - The default instance options, with display handle.
- `fn new_without_display_handle_from_env() -> Self` - Choose instance options entirely from environment variables.
- `fn new_with_display_handle_from_env(display: alloc::boxed::Box<dyn WgpuHasDisplayHandle>) -> Self` - Choose instance options entirely from environment variables, while including a display handle.
- `fn with_env(self: Self) -> Self` - Takes the given options, modifies them based on the environment variables, and returns the result.
- `fn with_display_handle(self: Self, display: alloc::boxed::Box<dyn WgpuHasDisplayHandle>) -> Self` - Appends the given `display` object to the descriptor.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::instance::InstanceFlags

*Struct*

Instance debugging flags.

These are not part of the WebGPU standard.

Defaults to enabling debugging-related flags if the build configuration has `debug_assertions`.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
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
- `fn iter(self: &Self) -> $crate::iter::Iter<InstanceFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<InstanceFlags>` - Yield a set of contained named flags values.
- `fn debugging() -> Self` - Enable recommended debugging and validation flags.
- `fn advanced_debugging() -> Self` - Enable advanced debugging and validation flags (potentially very slow).
- `fn from_build_config() -> Self` - Infer decent defaults from the build type.
- `fn from_env_or_default() -> Self` - Derive defaults from environment variables. See [`Self::with_env()`] for more information.
- `fn with_env(self: Self) -> Self` - Takes the given flags, modifies them based on the environment variables, and returns the result.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> InstanceFlags`
  - `fn all_named() -> InstanceFlags`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: InstanceFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Default**
  - `fn default() -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## wgpu_types::instance::MemoryBudgetThresholds

*Struct*

Memory budget thresholds used by backends to try to avoid high memory pressure situations.

Currently only the D3D12 and (optionally) Vulkan backends support these options.

**Fields:**
- `for_resource_creation: Option<u8>` - Threshold at which texture, buffer, query set and acceleration structure creation will start to return OOM errors.
- `for_device_loss: Option<u8>` - Threshold at which devices will become lost due to memory pressure.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::instance::WgpuHasDisplayHandle

*Trait*

A [`raw_window_handle::HasDisplayHandle`] that can be shared across threads and has no borrows.

This blanket trait is automatically implemented for all objects that qualify.



