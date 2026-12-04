**wgpu_core > registry**

# Module: registry

## Contents

**Structs**

- [`RegistryReport`](#registryreport)

---

## wgpu_core::registry::RegistryReport

*Struct*

**Fields:**
- `num_allocated: usize` - Count of IDs allocated by [`IdentityManager`]
- `num_kept_from_user: usize`
- `num_released_from_user: usize`
- `element_size: usize`

**Methods:**

- `fn is_empty(self: &Self) -> bool`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



