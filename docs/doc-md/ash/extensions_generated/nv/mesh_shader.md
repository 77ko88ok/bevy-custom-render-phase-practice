**ash > extensions_generated > nv > mesh_shader**

# Module: extensions_generated::nv::mesh_shader

## Contents

**Structs**

- [`Device`](#device) - VK_NV_mesh_shader device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_mesh_shader device-level function pointers

---

## ash::extensions_generated::nv::mesh_shader::Device

*Struct*

VK_NV_mesh_shader device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_draw_mesh_tasks(self: &Self, command_buffer: vk::CommandBuffer, task_count: u32, first_task: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawMeshTasksNV.html>
- `fn cmd_draw_mesh_tasks_indirect(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawMeshTasksIndirectNV.html>
- `fn cmd_draw_mesh_tasks_indirect_count(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, count_buffer: vk::Buffer, count_buffer_offset: vk::DeviceSize, max_draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawMeshTasksIndirectCountNV.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::mesh_shader::DeviceFn

*Struct*

Raw VK_NV_mesh_shader device-level function pointers

**Fields:**
- `cmd_draw_mesh_tasks_nv: PFN_vkCmdDrawMeshTasksNV`
- `cmd_draw_mesh_tasks_indirect_nv: PFN_vkCmdDrawMeshTasksIndirectNV`
- `cmd_draw_mesh_tasks_indirect_count_nv: PFN_vkCmdDrawMeshTasksIndirectCountNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



