**ash > extensions_generated > ext > mesh_shader**

# Module: extensions_generated::ext::mesh_shader

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_mesh_shader device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_mesh_shader device-level function pointers

---

## ash::extensions_generated::ext::mesh_shader::Device

*Struct*

VK_EXT_mesh_shader device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_draw_mesh_tasks(self: &Self, command_buffer: vk::CommandBuffer, group_count_x: u32, group_count_y: u32, group_count_z: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawMeshTasksEXT.html>
- `fn cmd_draw_mesh_tasks_indirect(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawMeshTasksIndirectEXT.html>
- `fn cmd_draw_mesh_tasks_indirect_count(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, count_buffer: vk::Buffer, count_buffer_offset: vk::DeviceSize, max_draw_count: u32, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawMeshTasksIndirectCountEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::mesh_shader::DeviceFn

*Struct*

Raw VK_EXT_mesh_shader device-level function pointers

**Fields:**
- `cmd_draw_mesh_tasks_ext: PFN_vkCmdDrawMeshTasksEXT`
- `cmd_draw_mesh_tasks_indirect_ext: PFN_vkCmdDrawMeshTasksIndirectEXT`
- `cmd_draw_mesh_tasks_indirect_count_ext: PFN_vkCmdDrawMeshTasksIndirectCountEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



