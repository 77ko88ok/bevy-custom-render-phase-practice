**ash > extensions_generated > ext > display_control**

# Module: extensions_generated::ext::display_control

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_display_control device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_display_control device-level function pointers

---

## ash::extensions_generated::ext::display_control::Device

*Struct*

VK_EXT_display_control device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::display_control::DeviceFn

*Struct*

Raw VK_EXT_display_control device-level function pointers

**Fields:**
- `display_power_control_ext: PFN_vkDisplayPowerControlEXT`
- `register_device_event_ext: PFN_vkRegisterDeviceEventEXT`
- `register_display_event_ext: PFN_vkRegisterDisplayEventEXT`
- `get_swapchain_counter_ext: PFN_vkGetSwapchainCounterEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



