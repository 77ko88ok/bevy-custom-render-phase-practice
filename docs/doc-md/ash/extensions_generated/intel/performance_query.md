**ash > extensions_generated > intel > performance_query**

# Module: extensions_generated::intel::performance_query

## Contents

**Structs**

- [`Device`](#device) - VK_INTEL_performance_query device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_INTEL_performance_query device-level function pointers

---

## ash::extensions_generated::intel::performance_query::Device

*Struct*

VK_INTEL_performance_query device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::intel::performance_query::DeviceFn

*Struct*

Raw VK_INTEL_performance_query device-level function pointers

**Fields:**
- `initialize_performance_api_intel: PFN_vkInitializePerformanceApiINTEL`
- `uninitialize_performance_api_intel: PFN_vkUninitializePerformanceApiINTEL`
- `cmd_set_performance_marker_intel: PFN_vkCmdSetPerformanceMarkerINTEL`
- `cmd_set_performance_stream_marker_intel: PFN_vkCmdSetPerformanceStreamMarkerINTEL`
- `cmd_set_performance_override_intel: PFN_vkCmdSetPerformanceOverrideINTEL`
- `acquire_performance_configuration_intel: PFN_vkAcquirePerformanceConfigurationINTEL`
- `release_performance_configuration_intel: PFN_vkReleasePerformanceConfigurationINTEL`
- `queue_set_performance_configuration_intel: PFN_vkQueueSetPerformanceConfigurationINTEL`
- `get_performance_parameter_intel: PFN_vkGetPerformanceParameterINTEL`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



