**ash > extensions_generated > ext > debug_utils**

# Module: extensions_generated::ext::debug_utils

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_debug_utils device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_debug_utils device-level function pointers
- [`Instance`](#instance) - VK_EXT_debug_utils instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_debug_utils instance-level function pointers

---

## ash::extensions_generated::ext::debug_utils::Device

*Struct*

VK_EXT_debug_utils device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn set_debug_utils_object_name(self: &Self, name_info: &vk::DebugUtilsObjectNameInfoEXT) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSetDebugUtilsObjectNameEXT.html>
- `fn set_debug_utils_object_tag(self: &Self, tag_info: &vk::DebugUtilsObjectTagInfoEXT) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSetDebugUtilsObjectTagEXT.html>
- `fn cmd_begin_debug_utils_label(self: &Self, command_buffer: vk::CommandBuffer, label: &vk::DebugUtilsLabelEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBeginDebugUtilsLabelEXT.html>
- `fn cmd_end_debug_utils_label(self: &Self, command_buffer: vk::CommandBuffer)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdEndDebugUtilsLabelEXT.html>
- `fn cmd_insert_debug_utils_label(self: &Self, command_buffer: vk::CommandBuffer, label: &vk::DebugUtilsLabelEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdInsertDebugUtilsLabelEXT.html>
- `fn queue_begin_debug_utils_label(self: &Self, queue: vk::Queue, label: &vk::DebugUtilsLabelEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueBeginDebugUtilsLabelEXT.html>
- `fn queue_end_debug_utils_label(self: &Self, queue: vk::Queue)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueEndDebugUtilsLabelEXT.html>
- `fn queue_insert_debug_utils_label(self: &Self, queue: vk::Queue, label: &vk::DebugUtilsLabelEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueInsertDebugUtilsLabelEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::debug_utils::DeviceFn

*Struct*

Raw VK_EXT_debug_utils device-level function pointers

**Fields:**
- `set_debug_utils_object_name_ext: PFN_vkSetDebugUtilsObjectNameEXT`
- `set_debug_utils_object_tag_ext: PFN_vkSetDebugUtilsObjectTagEXT`
- `queue_begin_debug_utils_label_ext: PFN_vkQueueBeginDebugUtilsLabelEXT`
- `queue_end_debug_utils_label_ext: PFN_vkQueueEndDebugUtilsLabelEXT`
- `queue_insert_debug_utils_label_ext: PFN_vkQueueInsertDebugUtilsLabelEXT`
- `cmd_begin_debug_utils_label_ext: PFN_vkCmdBeginDebugUtilsLabelEXT`
- `cmd_end_debug_utils_label_ext: PFN_vkCmdEndDebugUtilsLabelEXT`
- `cmd_insert_debug_utils_label_ext: PFN_vkCmdInsertDebugUtilsLabelEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::debug_utils::Instance

*Struct*

VK_EXT_debug_utils instance-level functions

**Methods:**

- `fn create_debug_utils_messenger(self: &Self, create_info: &vk::DebugUtilsMessengerCreateInfoEXT, allocator: Option<&vk::AllocationCallbacks>) -> VkResult<vk::DebugUtilsMessengerEXT>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDebugUtilsMessengerEXT.html>
- `fn destroy_debug_utils_messenger(self: &Self, messenger: vk::DebugUtilsMessengerEXT, allocator: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDebugUtilsMessengerEXT.html>
- `fn submit_debug_utils_message(self: &Self, message_severity: vk::DebugUtilsMessageSeverityFlagsEXT, message_types: vk::DebugUtilsMessageTypeFlagsEXT, callback_data: &vk::DebugUtilsMessengerCallbackDataEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSubmitDebugUtilsMessageEXT.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::debug_utils::InstanceFn

*Struct*

Raw VK_EXT_debug_utils instance-level function pointers

**Fields:**
- `create_debug_utils_messenger_ext: PFN_vkCreateDebugUtilsMessengerEXT`
- `destroy_debug_utils_messenger_ext: PFN_vkDestroyDebugUtilsMessengerEXT`
- `submit_debug_utils_message_ext: PFN_vkSubmitDebugUtilsMessageEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



