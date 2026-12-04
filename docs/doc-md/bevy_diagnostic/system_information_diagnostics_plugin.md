**bevy_diagnostic > system_information_diagnostics_plugin**

# Module: system_information_diagnostics_plugin

## Contents

**Structs**

- [`SystemInfo`](#systeminfo) - A resource that stores diagnostic information about the system.
- [`SystemInformationDiagnosticsPlugin`](#systeminformationdiagnosticsplugin) - Adds a System Information Diagnostic, specifically `cpu_usage` (in %) and `mem_usage` (in %)

---

## bevy_diagnostic::system_information_diagnostics_plugin::SystemInfo

*Struct*

A resource that stores diagnostic information about the system.
This information can be useful for debugging and profiling purposes.

# See also

[`SystemInformationDiagnosticsPlugin`] for more information.

**Fields:**
- `os: alloc::string::String` - OS name and version.
- `kernel: alloc::string::String` - System kernel version.
- `cpu: alloc::string::String` - CPU model name.
- `core_count: alloc::string::String` - Physical core count.
- `memory: alloc::string::String` - System RAM.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## bevy_diagnostic::system_information_diagnostics_plugin::SystemInformationDiagnosticsPlugin

*Struct*

Adds a System Information Diagnostic, specifically `cpu_usage` (in %) and `mem_usage` (in %)

Note that gathering system information is a time intensive task and therefore can't be done on every frame.
Any system diagnostics gathered by this plugin may not be current when you access them.

Supported targets:
* linux
* windows
* android
* macOS

NOT supported when using the `bevy/dynamic` feature even when using previously mentioned targets.

# See also

[`LogDiagnosticsPlugin`](crate::LogDiagnosticsPlugin) to output diagnostics to the console.

**Unit Struct**

**Methods:**


**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



