**wesl > pass > condcomp**

# Module: pass::condcomp

## Contents

**Structs**

- [`Features`](#features) - Toggle conditional compilation feature flags.

**Enums**

- [`Feature`](#feature) - Set the behavior for a feature flag during conditional translation.

**Functions**

- [`condcomp`](#condcomp) - Run the conditional translation phase, eliminating unused code branches.

---

## wesl::pass::condcomp::Feature

*Enum*

Set the behavior for a feature flag during conditional translation.

* `Keep` means that the feature flag will be left as-is. This is useful for
  incremental compilation, e.g. for generating shader variants
* `Error` means that unspecified feature flags will trigger a
  [`CondCompError::UnexpectedFeatureFlag`].

Default is `Disable`.

**Variants:**
- `Enable`
- `Disable`
- `Keep`
- `Error`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: bool) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wesl::pass::condcomp::Features

*Struct*

Toggle conditional compilation feature flags.

Conditional translation is incremental if [`field@Self::default`] is set to [`Feature::Keep`].
If not all feature flags are handled, the output will contain unevaluated `@if`
attributes and will therefore *not* be valid WGSL.

Feature flags set to `true` are enabled, and `false` are disabled. Feature flags not
present in `flags` are treated according to `default`.

**Fields:**
- `default: Feature`
- `flags: std::collections::HashMap<String, Feature>`

**Methods:**

- `fn new() -> Self`
- `fn set<impl ToString, impl Into<Feature>>(self: & mut Self, name: impl Trait, value: impl Trait)`

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::pass::condcomp::condcomp

*Function*

Run the conditional translation phase, eliminating unused code branches.

```rust
fn condcomp(module: & mut TranslationUnit, features: &Features) -> Result<(), crate::error::Error>
```



