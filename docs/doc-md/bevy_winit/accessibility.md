**bevy_winit > accessibility**

# Module: accessibility

## Contents

**Structs**

- [`AccessKitAdapters`](#accesskitadapters) - Maps window entities to their `AccessKit` [`Adapter`]s.
- [`AccessKitPlugin`](#accesskitplugin) - Implements winit-specific `AccessKit` functionality.
- [`WinitActionRequestHandler`](#winitactionrequesthandler) - Forwards `AccessKit` [`ActionRequest`]s from winit to an event channel.
- [`WinitActionRequestHandlers`](#winitactionrequesthandlers) - Maps window entities to their respective [`ActionRequest`]s.

**Constants**

- [`ACCESS_KIT_ADAPTERS`](#access_kit_adapters) - Temporary storage of access kit adapter data to replace usage of `!Send` resources. This will be replaced with proper

---

## bevy_winit::accessibility::ACCESS_KIT_ADAPTERS

*Constant*: `$crate::thread::LocalKey<core::cell::RefCell<AccessKitAdapters>>`

Temporary storage of access kit adapter data to replace usage of `!Send` resources. This will be replaced with proper
storage of `!Send` data after issue #17667 is complete.



## bevy_winit::accessibility::AccessKitAdapters

*Struct*

Maps window entities to their `AccessKit` [`Adapter`]s.

**Tuple Struct**: `(bevy_ecs::entity::EntityHashMap<accesskit_winit::Adapter>)`

**Methods:**

- `fn new() -> Self` - Creates a new empty `AccessKitAdapters`.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_winit::accessibility::AccessKitPlugin

*Struct*

Implements winit-specific `AccessKit` functionality.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_winit::accessibility::WinitActionRequestHandler

*Struct*

Forwards `AccessKit` [`ActionRequest`]s from winit to an event channel.

**Tuple Struct**: `(alloc::collections::VecDeque<accesskit::ActionRequest>)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_winit::accessibility::WinitActionRequestHandlers

*Struct*

Maps window entities to their respective [`ActionRequest`]s.

**Tuple Struct**: `(bevy_ecs::entity::EntityHashMap<alloc::sync::Arc<std::sync::Mutex<WinitActionRequestHandler>>>)`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



