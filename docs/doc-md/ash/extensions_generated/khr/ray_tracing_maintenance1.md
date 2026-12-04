**ash > extensions_generated > khr > ray_tracing_maintenance1**

# Module: extensions_generated::khr::ray_tracing_maintenance1

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_ray_tracing_maintenance1 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_ray_tracing_maintenance1 device-level function pointers

---

## ash::extensions_generated::khr::ray_tracing_maintenance1::Device

*Struct*

VK_KHR_ray_tracing_maintenance1 device-level functions

**Methods:**

- `fn cmd_trace_rays_indirect2(self: &Self, command_buffer: vk::CommandBuffer, indirect_device_address: vk::DeviceAddress)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdTraceRaysIndirect2KHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::ray_tracing_maintenance1::DeviceFn

*Struct*

Raw VK_KHR_ray_tracing_maintenance1 device-level function pointers

**Fields:**
- `cmd_trace_rays_indirect2_khr: PFN_vkCmdTraceRaysIndirect2KHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



