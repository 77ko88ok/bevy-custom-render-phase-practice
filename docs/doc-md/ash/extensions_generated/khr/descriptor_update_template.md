**ash > extensions_generated > khr > descriptor_update_template**

# Module: extensions_generated::khr::descriptor_update_template

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_descriptor_update_template device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_descriptor_update_template device-level function pointers

---

## ash::extensions_generated::khr::descriptor_update_template::Device

*Struct*

VK_KHR_descriptor_update_template device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::descriptor_update_template::DeviceFn

*Struct*

Raw VK_KHR_descriptor_update_template device-level function pointers

**Fields:**
- `create_descriptor_update_template_khr: PFN_vkCreateDescriptorUpdateTemplate`
- `destroy_descriptor_update_template_khr: PFN_vkDestroyDescriptorUpdateTemplate`
- `update_descriptor_set_with_template_khr: PFN_vkUpdateDescriptorSetWithTemplate`
- `cmd_push_descriptor_set_with_template_khr: PFN_vkCmdPushDescriptorSetWithTemplateKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



