**ash > extensions_generated > ext > vertex_input_dynamic_state**

# Module: extensions_generated::ext::vertex_input_dynamic_state

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_vertex_input_dynamic_state device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_vertex_input_dynamic_state device-level function pointers

---

## ash::extensions_generated::ext::vertex_input_dynamic_state::Device

*Struct*

VK_EXT_vertex_input_dynamic_state device-level functions

**Methods:**

- `fn cmd_set_vertex_input(self: &Self, command_buffer: vk::CommandBuffer, vertex_binding_descriptions: &[vk::VertexInputBindingDescription2EXT], vertex_attribute_descriptions: &[vk::VertexInputAttributeDescription2EXT])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetVertexInputEXT.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::vertex_input_dynamic_state::DeviceFn

*Struct*

Raw VK_EXT_vertex_input_dynamic_state device-level function pointers

**Fields:**
- `cmd_set_vertex_input_ext: PFN_vkCmdSetVertexInputEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



