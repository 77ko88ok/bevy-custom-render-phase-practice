**ash > extensions_generated > ext > debug_report**

# Module: extensions_generated::ext::debug_report

## Contents

**Structs**

- [`Instance`](#instance) - VK_EXT_debug_report instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_debug_report instance-level function pointers

---

## ash::extensions_generated::ext::debug_report::Instance

*Struct*

VK_EXT_debug_report instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn destroy_debug_report_callback(self: &Self, debug: vk::DebugReportCallbackEXT, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDebugReportCallbackEXT.html>
- `fn create_debug_report_callback(self: &Self, create_info: &vk::DebugReportCallbackCreateInfoEXT, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::DebugReportCallbackEXT>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDebugReportCallbackEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::debug_report::InstanceFn

*Struct*

Raw VK_EXT_debug_report instance-level function pointers

**Fields:**
- `create_debug_report_callback_ext: PFN_vkCreateDebugReportCallbackEXT`
- `destroy_debug_report_callback_ext: PFN_vkDestroyDebugReportCallbackEXT`
- `debug_report_message_ext: PFN_vkDebugReportMessageEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



