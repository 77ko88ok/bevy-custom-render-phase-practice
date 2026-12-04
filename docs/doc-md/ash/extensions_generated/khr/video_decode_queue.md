**ash > extensions_generated > khr > video_decode_queue**

# Module: extensions_generated::khr::video_decode_queue

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_video_decode_queue device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_video_decode_queue device-level function pointers

---

## ash::extensions_generated::khr::video_decode_queue::Device

*Struct*

VK_KHR_video_decode_queue device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::video_decode_queue::DeviceFn

*Struct*

Raw VK_KHR_video_decode_queue device-level function pointers

**Fields:**
- `cmd_decode_video_khr: PFN_vkCmdDecodeVideoKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



