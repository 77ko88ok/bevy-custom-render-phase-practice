**wgpu_core > command > transition_resources**

# Module: command::transition_resources

## Contents

**Enums**

- [`TransitionResourcesError`](#transitionresourceserror) - Error encountered while attempting to perform [`Global::command_encoder_transition_resources`].

---

## wgpu_core::command::transition_resources::TransitionResourcesError

*Enum*

Error encountered while attempting to perform [`Global::command_encoder_transition_resources`].

**Variants:**
- `Device(crate::device::DeviceError)`
- `EncoderState(crate::EncoderStateError)`
- `InvalidResource(crate::InvalidResourceError)`
- `ResourceUsage(crate::track::ResourceUsageCompatibilityError)`

**Trait Implementations:**

- **From**
  - `fn from(source: DeviceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: EncoderStateError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



