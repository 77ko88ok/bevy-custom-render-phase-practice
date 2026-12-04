**ash > extensions_generated > nv > device_generated_commands**

# Module: extensions_generated::nv::device_generated_commands

## Contents

**Structs**

- [`Device`](#device) - VK_NV_device_generated_commands device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_device_generated_commands device-level function pointers

---

## ash::extensions_generated::nv::device_generated_commands::Device

*Struct*

VK_NV_device_generated_commands device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::device_generated_commands::DeviceFn

*Struct*

Raw VK_NV_device_generated_commands device-level function pointers

**Fields:**
- `get_generated_commands_memory_requirements_nv: PFN_vkGetGeneratedCommandsMemoryRequirementsNV`
- `cmd_preprocess_generated_commands_nv: PFN_vkCmdPreprocessGeneratedCommandsNV`
- `cmd_execute_generated_commands_nv: PFN_vkCmdExecuteGeneratedCommandsNV`
- `cmd_bind_pipeline_shader_group_nv: PFN_vkCmdBindPipelineShaderGroupNV`
- `create_indirect_commands_layout_nv: PFN_vkCreateIndirectCommandsLayoutNV`
- `destroy_indirect_commands_layout_nv: PFN_vkDestroyIndirectCommandsLayoutNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



