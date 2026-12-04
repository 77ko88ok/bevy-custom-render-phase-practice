**bevy_pbr > diagnostic**

# Module: diagnostic

## Contents

**Structs**

- [`MaterialAllocatorDiagnosticPlugin`](#materialallocatordiagnosticplugin)

---

## bevy_pbr::diagnostic::MaterialAllocatorDiagnosticPlugin

*Struct*

**Generic Parameters:**
- M

**Methods:**

- `fn new(suffix: &'static str) -> Self`
- `fn slabs_diagnostic_path() -> DiagnosticPath` - Get the [`DiagnosticPath`] for slab count
- `fn slabs_size_diagnostic_path() -> DiagnosticPath` - Get the [`DiagnosticPath`] for total slabs size
- `fn allocations_diagnostic_path() -> DiagnosticPath` - Get the [`DiagnosticPath`] for material allocations

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut bevy_app::App)`



