**ash > extensions_generated > ext > private_data**

# Module: extensions_generated::ext::private_data

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_private_data device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_private_data device-level function pointers

---

## ash::extensions_generated::ext::private_data::Device

*Struct*

VK_EXT_private_data device-level functions

**Methods:**

- `fn create_private_data_slot(self: &Self, create_info: &vk::PrivateDataSlotCreateInfoEXT, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::PrivateDataSlotEXT>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreatePrivateDataSlotEXT.html>
- `fn destroy_private_data_slot(self: &Self, private_data_slot: vk::PrivateDataSlotEXT, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyPrivateDataSlotEXT.html>
- `fn set_private_data<T>(self: &Self, object: T, private_data_slot: vk::PrivateDataSlotEXT, data: u64) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSetPrivateDataEXT.html>
- `fn get_private_data<T>(self: &Self, object: T, private_data_slot: vk::PrivateDataSlotEXT) -> u64` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPrivateDataEXT.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::private_data::DeviceFn

*Struct*

Raw VK_EXT_private_data device-level function pointers

**Fields:**
- `create_private_data_slot_ext: PFN_vkCreatePrivateDataSlot`
- `destroy_private_data_slot_ext: PFN_vkDestroyPrivateDataSlot`
- `set_private_data_ext: PFN_vkSetPrivateData`
- `get_private_data_ext: PFN_vkGetPrivateData`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



