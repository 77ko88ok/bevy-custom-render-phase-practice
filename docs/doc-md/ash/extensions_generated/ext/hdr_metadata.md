**ash > extensions_generated > ext > hdr_metadata**

# Module: extensions_generated::ext::hdr_metadata

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_hdr_metadata device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_hdr_metadata device-level function pointers

---

## ash::extensions_generated::ext::hdr_metadata::Device

*Struct*

VK_EXT_hdr_metadata device-level functions

**Methods:**

- `fn set_hdr_metadata(self: &Self, swapchains: &[vk::SwapchainKHR], metadata: &[vk::HdrMetadataEXT])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSetHdrMetadataEXT.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::hdr_metadata::DeviceFn

*Struct*

Raw VK_EXT_hdr_metadata device-level function pointers

**Fields:**
- `set_hdr_metadata_ext: PFN_vkSetHdrMetadataEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



