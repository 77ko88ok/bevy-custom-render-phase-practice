**ash > extensions_generated > ext > validation_cache**

# Module: extensions_generated::ext::validation_cache

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_validation_cache device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_validation_cache device-level function pointers

---

## ash::extensions_generated::ext::validation_cache::Device

*Struct*

VK_EXT_validation_cache device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::validation_cache::DeviceFn

*Struct*

Raw VK_EXT_validation_cache device-level function pointers

**Fields:**
- `create_validation_cache_ext: PFN_vkCreateValidationCacheEXT`
- `destroy_validation_cache_ext: PFN_vkDestroyValidationCacheEXT`
- `merge_validation_caches_ext: PFN_vkMergeValidationCachesEXT`
- `get_validation_cache_data_ext: PFN_vkGetValidationCacheDataEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



