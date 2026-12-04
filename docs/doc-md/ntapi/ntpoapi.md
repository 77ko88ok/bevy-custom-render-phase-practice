**ntapi > ntpoapi**

# Module: ntpoapi

## Contents

**Structs**

- [`COUNTED_REASON_CONTEXT`](#counted_reason_context)
- [`COUNTED_REASON_CONTEXT_u_s`](#counted_reason_context_u_s)
- [`POWER_STATE_HANDLER`](#power_state_handler)
- [`POWER_STATE_NOTIFY_HANDLER`](#power_state_notify_handler)
- [`PROCESSOR_POWER_INFORMATION`](#processor_power_information)
- [`SYSTEM_POWER_INFORMATION`](#system_power_information)
- [`SYSTEM_POWER_STATE_CONTEXT`](#system_power_state_context)

**Unions**

- [`COUNTED_REASON_CONTEXT_u`](#counted_reason_context_u)
- [`POWER_STATE`](#power_state)

**Functions**

- [`NtGetDevicePowerState`](#ntgetdevicepowerstate)
- [`NtInitiatePowerAction`](#ntinitiatepoweraction)
- [`NtIsSystemResumeAutomatic`](#ntissystemresumeautomatic)
- [`NtPowerInformation`](#ntpowerinformation)
- [`NtRequestWakeupLatency`](#ntrequestwakeuplatency)
- [`NtSetSystemPowerState`](#ntsetsystempowerstate)
- [`NtSetThreadExecutionState`](#ntsetthreadexecutionstate)

**Constants**

- [`DevicePowerState`](#devicepowerstate)
- [`PowerStateMaximum`](#powerstatemaximum)
- [`PowerStateShutdownOff`](#powerstateshutdownoff)
- [`PowerStateShutdownReset`](#powerstateshutdownreset)
- [`PowerStateSleeping1`](#powerstatesleeping1)
- [`PowerStateSleeping2`](#powerstatesleeping2)
- [`PowerStateSleeping3`](#powerstatesleeping3)
- [`PowerStateSleeping4`](#powerstatesleeping4)
- [`PowerStateSleeping4Firmware`](#powerstatesleeping4firmware)
- [`SystemPowerState`](#systempowerstate)

**Type Aliases**

- [`PCOUNTED_REASON_CONTEXT`](#pcounted_reason_context)
- [`PENTER_STATE_HANDLER`](#penter_state_handler)
- [`PENTER_STATE_NOTIFY_HANDLER`](#penter_state_notify_handler)
- [`PENTER_STATE_SYSTEM_HANDLER`](#penter_state_system_handler)
- [`POWER_STATE_HANDLER_TYPE`](#power_state_handler_type)
- [`POWER_STATE_TYPE`](#power_state_type)
- [`PPOWER_STATE`](#ppower_state)
- [`PPOWER_STATE_HANDLER`](#ppower_state_handler)
- [`PPOWER_STATE_HANDLER_TYPE`](#ppower_state_handler_type)
- [`PPOWER_STATE_NOTIFY_HANDLER`](#ppower_state_notify_handler)
- [`PPOWER_STATE_TYPE`](#ppower_state_type)
- [`PPROCESSOR_POWER_INFORMATION`](#pprocessor_power_information)
- [`PSYSTEM_POWER_INFORMATION`](#psystem_power_information)
- [`PSYSTEM_POWER_STATE_CONTEXT`](#psystem_power_state_context)

---

## ntapi::ntpoapi::COUNTED_REASON_CONTEXT

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `u: COUNTED_REASON_CONTEXT_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> COUNTED_REASON_CONTEXT`



## ntapi::ntpoapi::COUNTED_REASON_CONTEXT_u

*Union*

**Fields:**
- `s: COUNTED_REASON_CONTEXT_u_s`
- `SimpleString: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> COUNTED_REASON_CONTEXT_u`



## ntapi::ntpoapi::COUNTED_REASON_CONTEXT_u_s

*Struct*

**Fields:**
- `ResourceFileName: winapi::shared::ntdef::UNICODE_STRING`
- `ResourceReasonId: winapi::shared::ntdef::USHORT`
- `StringCount: winapi::shared::ntdef::ULONG`
- `ReasonStrings: winapi::shared::ntdef::PUNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> COUNTED_REASON_CONTEXT_u_s`



## ntapi::ntpoapi::DevicePowerState

*Constant*: `POWER_STATE_TYPE`



## ntapi::ntpoapi::NtGetDevicePowerState

*Function*

```rust
fn NtGetDevicePowerState(Device: HANDLE, State: PDEVICE_POWER_STATE) -> NTSTATUS
```



## ntapi::ntpoapi::NtInitiatePowerAction

*Function*

```rust
fn NtInitiatePowerAction(SystemAction: POWER_ACTION, LightestSystemState: SYSTEM_POWER_STATE, Flags: ULONG, Asynchronous: BOOLEAN) -> NTSTATUS
```



## ntapi::ntpoapi::NtIsSystemResumeAutomatic

*Function*

```rust
fn NtIsSystemResumeAutomatic() -> BOOLEAN
```



## ntapi::ntpoapi::NtPowerInformation

*Function*

```rust
fn NtPowerInformation(InformationLevel: POWER_INFORMATION_LEVEL, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG) -> NTSTATUS
```



## ntapi::ntpoapi::NtRequestWakeupLatency

*Function*

```rust
fn NtRequestWakeupLatency(latency: LATENCY_TIME) -> NTSTATUS
```



## ntapi::ntpoapi::NtSetSystemPowerState

*Function*

```rust
fn NtSetSystemPowerState(SystemAction: POWER_ACTION, LightestSystemState: SYSTEM_POWER_STATE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntpoapi::NtSetThreadExecutionState

*Function*

```rust
fn NtSetThreadExecutionState(NewFlags: EXECUTION_STATE, PreviousFlags: PEXECUTION_STATE) -> NTSTATUS
```



## ntapi::ntpoapi::PCOUNTED_REASON_CONTEXT

*Type Alias*: `*mut COUNTED_REASON_CONTEXT`



## ntapi::ntpoapi::PENTER_STATE_HANDLER

*Type Alias*: `Option<fn(...)>`



## ntapi::ntpoapi::PENTER_STATE_NOTIFY_HANDLER

*Type Alias*: `Option<fn(...)>`



## ntapi::ntpoapi::PENTER_STATE_SYSTEM_HANDLER

*Type Alias*: `Option<fn(...)>`



## ntapi::ntpoapi::POWER_STATE

*Union*

**Fields:**
- `SystemState: winapi::um::winnt::SYSTEM_POWER_STATE`
- `DeviceState: winapi::um::winnt::DEVICE_POWER_STATE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_STATE`



## ntapi::ntpoapi::POWER_STATE_HANDLER

*Struct*

**Fields:**
- `Type: POWER_STATE_HANDLER_TYPE`
- `RtcWake: winapi::shared::ntdef::BOOLEAN`
- `Spare: [winapi::shared::ntdef::UCHAR; 3]`
- `Handler: PENTER_STATE_HANDLER`
- `Context: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_STATE_HANDLER`



## ntapi::ntpoapi::POWER_STATE_HANDLER_TYPE

*Type Alias*: `u32`



## ntapi::ntpoapi::POWER_STATE_NOTIFY_HANDLER

*Struct*

**Fields:**
- `Handler: PENTER_STATE_NOTIFY_HANDLER`
- `Context: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_STATE_NOTIFY_HANDLER`



## ntapi::ntpoapi::POWER_STATE_TYPE

*Type Alias*: `u32`



## ntapi::ntpoapi::PPOWER_STATE

*Type Alias*: `*mut POWER_STATE`



## ntapi::ntpoapi::PPOWER_STATE_HANDLER

*Type Alias*: `*mut POWER_STATE_HANDLER`



## ntapi::ntpoapi::PPOWER_STATE_HANDLER_TYPE

*Type Alias*: `*mut POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::PPOWER_STATE_NOTIFY_HANDLER

*Type Alias*: `*mut POWER_STATE_NOTIFY_HANDLER`



## ntapi::ntpoapi::PPOWER_STATE_TYPE

*Type Alias*: `*mut POWER_STATE_TYPE`



## ntapi::ntpoapi::PPROCESSOR_POWER_INFORMATION

*Type Alias*: `*mut PROCESSOR_POWER_INFORMATION`



## ntapi::ntpoapi::PROCESSOR_POWER_INFORMATION

*Struct*

**Fields:**
- `Number: winapi::shared::ntdef::ULONG`
- `MaxMhz: winapi::shared::ntdef::ULONG`
- `CurrentMhz: winapi::shared::ntdef::ULONG`
- `MhzLimit: winapi::shared::ntdef::ULONG`
- `MaxIdleState: winapi::shared::ntdef::ULONG`
- `CurrentIdleState: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_POWER_INFORMATION`



## ntapi::ntpoapi::PSYSTEM_POWER_INFORMATION

*Type Alias*: `*mut SYSTEM_POWER_INFORMATION`



## ntapi::ntpoapi::PSYSTEM_POWER_STATE_CONTEXT

*Type Alias*: `*mut SYSTEM_POWER_STATE_CONTEXT`



## ntapi::ntpoapi::PowerStateMaximum

*Constant*: `POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::PowerStateShutdownOff

*Constant*: `POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::PowerStateShutdownReset

*Constant*: `POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::PowerStateSleeping1

*Constant*: `POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::PowerStateSleeping2

*Constant*: `POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::PowerStateSleeping3

*Constant*: `POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::PowerStateSleeping4

*Constant*: `POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::PowerStateSleeping4Firmware

*Constant*: `POWER_STATE_HANDLER_TYPE`



## ntapi::ntpoapi::SYSTEM_POWER_INFORMATION

*Struct*

**Fields:**
- `MaxIdlenessAllowed: winapi::shared::ntdef::ULONG`
- `Idleness: winapi::shared::ntdef::ULONG`
- `TimeRemaining: winapi::shared::ntdef::ULONG`
- `CoolingMode: winapi::shared::ntdef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POWER_INFORMATION`



## ntapi::ntpoapi::SYSTEM_POWER_STATE_CONTEXT

*Struct*

**Fields:**
- `ContextAsUlong: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn Reserved1(self: &Self) -> ULONG`
- `fn set_Reserved1(self: & mut Self, val: ULONG)`
- `fn TargetSystemState(self: &Self) -> ULONG`
- `fn set_TargetSystemState(self: & mut Self, val: ULONG)`
- `fn EffectiveSystemState(self: &Self) -> ULONG`
- `fn set_EffectiveSystemState(self: & mut Self, val: ULONG)`
- `fn CurrentSystemState(self: &Self) -> ULONG`
- `fn set_CurrentSystemState(self: & mut Self, val: ULONG)`
- `fn IgnoreHibernationPath(self: &Self) -> ULONG`
- `fn set_IgnoreHibernationPath(self: & mut Self, val: ULONG)`
- `fn PseudoTransition(self: &Self) -> ULONG`
- `fn set_PseudoTransition(self: & mut Self, val: ULONG)`
- `fn Reserved2(self: &Self) -> ULONG`
- `fn set_Reserved2(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POWER_STATE_CONTEXT`



## ntapi::ntpoapi::SystemPowerState

*Constant*: `POWER_STATE_TYPE`



