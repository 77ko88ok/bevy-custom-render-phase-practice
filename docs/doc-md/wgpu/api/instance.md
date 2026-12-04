**wgpu > api > instance**

# Module: api::instance

## Contents

**Structs**

- [`Instance`](#instance) - Contains the various entry points to start interacting with the system's GPUs.
- [`WgslLanguageFeatures`](#wgsllanguagefeatures) - WGSL language extensions.

---

## wgpu::api::instance::Instance

*Struct*

Contains the various entry points to start interacting with the system's GPUs.

This is the first thing you create when using wgpu.
Its primary use is to create [`Adapter`]s and [`Surface`]s.

Does not have to be kept alive.

Corresponds to [WebGPU `GPU`](https://gpuweb.github.io/gpuweb/#gpu-interface).

**Methods:**

- `fn new(desc: InstanceDescriptor) -> Self` - Create an new instance of wgpu using the given options and enabled backends.
- `fn enabled_backend_features() -> Backends` - Returns which backends can be picked for the current build configuration.
- `fn wgsl_language_features(self: &Self) -> WgslLanguageFeatures` - Returns the set of [WGSL language extensions] supported by this instance.
- `fn enumerate_adapters(self: &Self, backends: Backends) -> impl Trait` - Retrieves all available [`Adapter`]s that match the given [`Backends`].
- `fn request_adapter(self: &Self, options: &RequestAdapterOptions) -> impl Trait` - Retrieves an [`Adapter`] which matches the given [`RequestAdapterOptions`].
- `fn create_surface<'window, impl Into<SurfaceTarget<'window>>>(self: &Self, target: impl Trait) -> Result<Surface<'window>, CreateSurfaceError>` - Creates a new surface targeting a given window/canvas/surface/etc..
- `fn create_surface_unsafe<'window>(self: &Self, target: SurfaceTargetUnsafe) -> Result<Surface<'window>, CreateSurfaceError>` - Creates a new surface targeting a given window/canvas/surface/etc. using an unsafe target.
- `fn poll_all(self: &Self, force_wait: bool) -> bool` - Polls all devices.
- `fn generate_report(self: &Self) -> Option<wgc::global::GlobalReport>` - Generates memory report.
- `fn from_hal<A>(hal_instance: <A as >::Instance) -> Self` - Create an new instance of wgpu from a wgpu-hal instance. This is often useful
- `fn as_hal<A>(self: &Self) -> Option<&<A as >::Instance>` - Get the [`wgpu_hal`] instance from this `Instance`.
- `fn create_adapter_from_hal<A>(self: &Self, hal_adapter: hal::ExposedAdapter<A>) -> Adapter` - Converts a wgpu-hal [`hal::ExposedAdapter`] to a wgpu [`Adapter`].
- `fn from_core(core_instance: wgc::instance::Instance) -> Self` - Create an new instance of wgpu from a wgpu-core instance.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Default**
  - `fn default() -> Self` - Creates a new instance of wgpu with default options.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## wgpu::api::instance::WgslLanguageFeatures

*Struct*

WGSL language extensions.

WGSL spec.: <https://www.w3.org/TR/WGSL/#language-extensions-sec>

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> $crate::iter::Iter<WgslLanguageFeatures>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<WgslLanguageFeatures>` - Yield a set of contained named flags values.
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

**Traits:** Eq, PublicFlags

**Trait Implementations:**

- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> WgslLanguageFeatures`
  - `fn all_named() -> WgslLanguageFeatures`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitOr**
  - `fn bitor(self: Self, other: WgslLanguageFeatures) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.



