**ash > entry**

# Module: entry

## Contents

**Structs**

- [`Entry`](#entry) - Holds the Vulkan functions independent of a particular instance
- [`MissingEntryPoint`](#missingentrypoint)

---

## ash::entry::Entry

*Struct*

Holds the Vulkan functions independent of a particular instance

**Methods:**

- `fn fp_v1_1(self: &Self) -> &crate::EntryFnV1_1`
- `fn enumerate_instance_version(self: &Self) -> VkResult<u32>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumerateInstanceVersion.html>
- `fn load() -> Result<Self, LoadingError>` - Load default Vulkan library for the current platform
- `fn load_from<impl AsRef<std::ffi::OsStr>>(path: impl Trait) -> Result<Self, LoadingError>` - Load Vulkan library at `path`
- `fn from_static_fn(static_fn: crate::StaticFn) -> Self` - Load entry points based on an already-loaded [`crate::StaticFn`]
- `fn from_parts_1_1(static_fn: crate::StaticFn, entry_fn_1_0: crate::EntryFnV1_0, entry_fn_1_1: crate::EntryFnV1_1) -> Self`
- `fn fp_v1_0(self: &Self) -> &crate::EntryFnV1_0`
- `fn static_fn(self: &Self) -> &crate::StaticFn`
- `fn try_enumerate_instance_version(self: &Self) -> VkResult<Option<u32>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumerateInstanceVersion.html>
- `fn create_instance(self: &Self, create_info: &vk::InstanceCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<Instance>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateInstance.html>
- `fn enumerate_instance_layer_properties(self: &Self) -> VkResult<Vec<vk::LayerProperties>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumerateInstanceLayerProperties.html>
- `fn enumerate_instance_extension_properties(self: &Self, layer_name: Option<&ffi::CStr>) -> VkResult<Vec<vk::ExtensionProperties>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumerateInstanceExtensionProperties.html>
- `fn get_instance_proc_addr(self: &Self, instance: vk::Instance, p_name: *const ffi::c_char) -> vk::PFN_vkVoidFunction` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetInstanceProcAddr.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::entry::MissingEntryPoint

*Struct*

**Unit Struct**



