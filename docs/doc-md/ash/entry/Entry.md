**ash > entry > Entry**

# Module: entry::Entry

## Contents

**Functions**

- [`create_instance`](#create_instance) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateInstance.html>
- [`from_parts_1_1`](#from_parts_1_1)
- [`from_static_fn`](#from_static_fn) - Load entry points based on an already-loaded [`crate::StaticFn`]
- [`load`](#load) - Load default Vulkan library for the current platform
- [`try_enumerate_instance_version`](#try_enumerate_instance_version) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumerateInstanceVersion.html>

---

## ash::entry::Entry::create_instance

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateInstance.html>

# Safety

The resulting [`Instance`] and any function-pointer objects (e.g. [`Device`][crate::Device]
and extensions like [`khr::swapchain::Device`]) loaded from it may not be used after
this [`Entry`] object is dropped, unless it was crated using [`Entry::linked()`] or
[`Entry::from_parts_1_1()`].

[`Instance`] does _not_ implement [drop][drop()] semantics and can only be destroyed via
[`destroy_instance()`][Instance::destroy_instance()].

```rust
fn create_instance(self: &Self, create_info: &vk::InstanceCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<Instance>
```



## ash::entry::Entry::from_parts_1_1

*Function*

```rust
fn from_parts_1_1(static_fn: crate::StaticFn, entry_fn_1_0: crate::EntryFnV1_0, entry_fn_1_1: crate::EntryFnV1_1) -> Self
```



## ash::entry::Entry::from_static_fn

*Function*

Load entry points based on an already-loaded [`crate::StaticFn`]

# Safety

`static_fn` must contain valid function pointers that comply with the semantics specified
by Vulkan 1.0, which must remain valid for at least the lifetime of the returned [`Entry`].

```rust
fn from_static_fn(static_fn: crate::StaticFn) -> Self
```



## ash::entry::Entry::load

*Function*

Load default Vulkan library for the current platform

Prefer this over [`linked()`][Self::linked()] when your application can gracefully handle
environments that lack Vulkan support, and when the build environment might not have Vulkan
development packages installed (e.g. the Vulkan SDK, or Ubuntu's `libvulkan-dev`).

# Safety

`dlopen`ing native libraries is inherently unsafe. The safety guidelines
for [`Library::new()`] and [`Library::get()`] apply here.

No Vulkan functions loaded directly or indirectly from this [`Entry`]
may be called after it is [dropped][drop()].

# Example

```no_run
use ash::{vk, Entry};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let entry = unsafe { Entry::load()? };
let app_info = vk::ApplicationInfo {
    api_version: vk::make_api_version(0, 1, 0, 0),
    ..Default::default()
};
let create_info = vk::InstanceCreateInfo {
    p_application_info: &app_info,
    ..Default::default()
};
let instance = unsafe { entry.create_instance(&create_info, None)? };
# Ok(()) }
```

```rust
fn load() -> Result<Self, LoadingError>
```



## ash::entry::Entry::try_enumerate_instance_version

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumerateInstanceVersion.html>

# Example

```no_run
# use ash::{Entry, vk};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let entry = Entry::linked();
match unsafe { entry.try_enumerate_instance_version() }? {
    // Vulkan 1.1+
    Some(version) => {
        let major = vk::version_major(version);
        let minor = vk::version_minor(version);
        let patch = vk::version_patch(version);
    },
    // Vulkan 1.0
    None => {},
}
# Ok(()) }
```

```rust
fn try_enumerate_instance_version(self: &Self) -> VkResult<Option<u32>>
```



