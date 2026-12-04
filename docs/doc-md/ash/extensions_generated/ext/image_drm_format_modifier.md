**ash > extensions_generated > ext > image_drm_format_modifier**

# Module: extensions_generated::ext::image_drm_format_modifier

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_image_drm_format_modifier device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_image_drm_format_modifier device-level function pointers

---

## ash::extensions_generated::ext::image_drm_format_modifier::Device

*Struct*

VK_EXT_image_drm_format_modifier device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_image_drm_format_modifier_properties(self: &Self, image: vk::Image, properties: & mut vk::ImageDrmFormatModifierPropertiesEXT) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageDrmFormatModifierPropertiesEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::image_drm_format_modifier::DeviceFn

*Struct*

Raw VK_EXT_image_drm_format_modifier device-level function pointers

**Fields:**
- `get_image_drm_format_modifier_properties_ext: PFN_vkGetImageDrmFormatModifierPropertiesEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



