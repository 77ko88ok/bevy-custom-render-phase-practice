**bevy_render > diagnostic > mesh_allocator_diagnostic_plugin**

# Module: diagnostic::mesh_allocator_diagnostic_plugin

## Contents

**Structs**

- [`MeshAllocatorDiagnosticPlugin`](#meshallocatordiagnosticplugin)

---

## bevy_render::diagnostic::mesh_allocator_diagnostic_plugin::MeshAllocatorDiagnosticPlugin

*Struct*

**Unit Struct**

**Methods:**

- `fn slabs_diagnostic_path() -> &'static DiagnosticPath` - Get the [`DiagnosticPath`] for slab count
- `fn slabs_size_diagnostic_path() -> &'static DiagnosticPath` - Get the [`DiagnosticPath`] for total slabs size
- `fn allocations_diagnostic_path() -> &'static DiagnosticPath` - Get the [`DiagnosticPath`] for mesh allocations

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut bevy_app::App)`



