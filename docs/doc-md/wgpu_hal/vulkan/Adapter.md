**wgpu_hal > vulkan > adapter**

# Module: vulkan::adapter

## Contents

**Structs**

- [`PhysicalDeviceFeatures`](#physicaldevicefeatures) - Features supported by a [`vk::PhysicalDevice`] and its extensions.
- [`PhysicalDeviceProperties`](#physicaldeviceproperties) - Vulkan "properties" structures gathered about a physical device.

---

## wgpu_hal::vulkan::adapter::PhysicalDeviceFeatures

*Struct*

Features supported by a [`vk::PhysicalDevice`] and its extensions.

This is used in two phases:

- When enumerating adapters, this represents the features offered by the
  adapter. [`Instance::expose_adapter`] calls `vkGetPhysicalDeviceFeatures2`
  (or `vkGetPhysicalDeviceFeatures` if that is not available) to collect
  this information about the `VkPhysicalDevice` represented by the
  `wgpu_hal::ExposedAdapter`.

- When opening a device, this represents the features we would like to
  enable. At `wgpu_hal::Device` construction time,
  [`PhysicalDeviceFeatures::from_extensions_and_requested_features`]
  constructs an value of this type indicating which Vulkan features to
  enable, based on the `wgpu_types::Features` requested.

[`Instance::expose_adapter`]: super::Instance::expose_adapter

**Methods:**

- `fn get_core(self: &Self) -> vk::PhysicalDeviceFeatures`
- `fn add_to_device_create<'a>(self: &'a  mut Self, info: vk::DeviceCreateInfo<'a>) -> vk::DeviceCreateInfo<'a>` - Add the members of `self` into `info.enabled_features` and its `p_next` chain.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## wgpu_hal::vulkan::adapter::PhysicalDeviceProperties

*Struct*

Vulkan "properties" structures gathered about a physical device.

This structure holds the properties of a [`vk::PhysicalDevice`]:
- the standard Vulkan device properties
- the `VkExtensionProperties` structs for all available extensions, and
- the per-extension properties structures for the available extensions that
  `wgpu` cares about.

Generally, if you get it from any of these functions, it's stored
here:
- `vkEnumerateDeviceExtensionProperties`
- `vkGetPhysicalDeviceProperties`
- `vkGetPhysicalDeviceProperties2`

This also includes a copy of the device API version, since we can
use that as a shortcut for searching for an extension, if the
extension has been promoted to core in the current version.

This does not include device features; for those, see
[`PhysicalDeviceFeatures`].



