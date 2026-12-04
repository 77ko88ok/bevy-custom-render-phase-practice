**ash > extensions_generated > nvx > image_view_handle**

# Module: extensions_generated::nvx::image_view_handle

## Contents

**Structs**

- [`Device`](#device) - VK_NVX_image_view_handle device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NVX_image_view_handle device-level function pointers

---

## ash::extensions_generated::nvx::image_view_handle::Device

*Struct*

VK_NVX_image_view_handle device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nvx::image_view_handle::DeviceFn

*Struct*

Raw VK_NVX_image_view_handle device-level function pointers

**Fields:**
- `get_image_view_handle_nvx: PFN_vkGetImageViewHandleNVX`
- `get_image_view_address_nvx: PFN_vkGetImageViewAddressNVX`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



