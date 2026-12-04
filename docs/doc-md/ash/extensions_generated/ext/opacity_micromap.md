**ash > extensions_generated > ext > opacity_micromap**

# Module: extensions_generated::ext::opacity_micromap

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_opacity_micromap device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_opacity_micromap device-level function pointers

---

## ash::extensions_generated::ext::opacity_micromap::Device

*Struct*

VK_EXT_opacity_micromap device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::opacity_micromap::DeviceFn

*Struct*

Raw VK_EXT_opacity_micromap device-level function pointers

**Fields:**
- `create_micromap_ext: PFN_vkCreateMicromapEXT`
- `destroy_micromap_ext: PFN_vkDestroyMicromapEXT`
- `cmd_build_micromaps_ext: PFN_vkCmdBuildMicromapsEXT`
- `build_micromaps_ext: PFN_vkBuildMicromapsEXT`
- `copy_micromap_ext: PFN_vkCopyMicromapEXT`
- `copy_micromap_to_memory_ext: PFN_vkCopyMicromapToMemoryEXT`
- `copy_memory_to_micromap_ext: PFN_vkCopyMemoryToMicromapEXT`
- `write_micromaps_properties_ext: PFN_vkWriteMicromapsPropertiesEXT`
- `cmd_copy_micromap_ext: PFN_vkCmdCopyMicromapEXT`
- `cmd_copy_micromap_to_memory_ext: PFN_vkCmdCopyMicromapToMemoryEXT`
- `cmd_copy_memory_to_micromap_ext: PFN_vkCmdCopyMemoryToMicromapEXT`
- `cmd_write_micromaps_properties_ext: PFN_vkCmdWriteMicromapsPropertiesEXT`
- `get_device_micromap_compatibility_ext: PFN_vkGetDeviceMicromapCompatibilityEXT`
- `get_micromap_build_sizes_ext: PFN_vkGetMicromapBuildSizesEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



