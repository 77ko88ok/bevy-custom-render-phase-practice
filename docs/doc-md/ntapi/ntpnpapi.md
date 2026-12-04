**ntapi > ntpnpapi**

# Module: ntpnpapi

## Contents

**Structs**

- [`PLUGPLAY_EVENT_BLOCK`](#plugplay_event_block)
- [`PLUGPLAY_EVENT_BLOCK_u_BlockedDriverNotification`](#plugplay_event_block_u_blockeddrivernotification)
- [`PLUGPLAY_EVENT_BLOCK_u_CustomNotification`](#plugplay_event_block_u_customnotification)
- [`PLUGPLAY_EVENT_BLOCK_u_DeviceClass`](#plugplay_event_block_u_deviceclass)
- [`PLUGPLAY_EVENT_BLOCK_u_InstallDevice`](#plugplay_event_block_u_installdevice)
- [`PLUGPLAY_EVENT_BLOCK_u_InvalidIDNotification`](#plugplay_event_block_u_invalididnotification)
- [`PLUGPLAY_EVENT_BLOCK_u_PowerNotification`](#plugplay_event_block_u_powernotification)
- [`PLUGPLAY_EVENT_BLOCK_u_ProfileNotification`](#plugplay_event_block_u_profilenotification)
- [`PLUGPLAY_EVENT_BLOCK_u_TargetDevice`](#plugplay_event_block_u_targetdevice)
- [`PLUGPLAY_EVENT_BLOCK_u_VetoNotification`](#plugplay_event_block_u_vetonotification)

**Unions**

- [`PLUGPLAY_EVENT_BLOCK_u`](#plugplay_event_block_u)

**Functions**

- [`NtDisableLastKnownGood`](#ntdisablelastknowngood)
- [`NtEnableLastKnownGood`](#ntenablelastknowngood)
- [`NtGetPlugPlayEvent`](#ntgetplugplayevent)
- [`NtPlugPlayControl`](#ntplugplaycontrol)
- [`NtReplacePartitionUnit`](#ntreplacepartitionunit)
- [`NtSerializeBoot`](#ntserializeboot)

**Constants**

- [`BlockedDriverEvent`](#blockeddriverevent)
- [`CustomDeviceEvent`](#customdeviceevent)
- [`DeviceArrivalEvent`](#devicearrivalevent)
- [`DeviceClassChangeEvent`](#deviceclasschangeevent)
- [`DeviceInstallEvent`](#deviceinstallevent)
- [`HardwareProfileChangeEvent`](#hardwareprofilechangeevent)
- [`InvalidIDEvent`](#invalididevent)
- [`MaxPlugEventCategory`](#maxplugeventcategory)
- [`MaxPlugPlayControl`](#maxplugplaycontrol)
- [`PlugPlayControlDeregisterDevice`](#plugplaycontrolderegisterdevice)
- [`PlugPlayControlDeviceClassAssociation`](#plugplaycontroldeviceclassassociation)
- [`PlugPlayControlDeviceStatus`](#plugplaycontroldevicestatus)
- [`PlugPlayControlEnumerateDevice`](#plugplaycontrolenumeratedevice)
- [`PlugPlayControlGenerateLegacyDevice`](#plugplaycontrolgeneratelegacydevice)
- [`PlugPlayControlGetBlockedDriverList`](#plugplaycontrolgetblockeddriverlist)
- [`PlugPlayControlGetDeviceDepth`](#plugplaycontrolgetdevicedepth)
- [`PlugPlayControlGetDeviceInterfaceEnabled`](#plugplaycontrolgetdeviceinterfaceenabled)
- [`PlugPlayControlGetInterfaceDeviceAlias`](#plugplaycontrolgetinterfacedevicealias)
- [`PlugPlayControlGetInterfaceDeviceList`](#plugplaycontrolgetinterfacedevicelist)
- [`PlugPlayControlGetRelatedDevice`](#plugplaycontrolgetrelateddevice)
- [`PlugPlayControlHaltDevice`](#plugplaycontrolhaltdevice)
- [`PlugPlayControlInitializeDevice`](#plugplaycontrolinitializedevice)
- [`PlugPlayControlProperty`](#plugplaycontrolproperty)
- [`PlugPlayControlQueryAndRemoveDevice`](#plugplaycontrolqueryandremovedevice)
- [`PlugPlayControlQueryConflictList`](#plugplaycontrolqueryconflictlist)
- [`PlugPlayControlQueryDeviceRelations`](#plugplaycontrolquerydevicerelations)
- [`PlugPlayControlRegisterNewDevice`](#plugplaycontrolregisternewdevice)
- [`PlugPlayControlResetDevice`](#plugplaycontrolresetdevice)
- [`PlugPlayControlRetrieveDock`](#plugplaycontrolretrievedock)
- [`PlugPlayControlStartDevice`](#plugplaycontrolstartdevice)
- [`PlugPlayControlTargetDeviceRelation`](#plugplaycontroltargetdevicerelation)
- [`PlugPlayControlUnlockDevice`](#plugplaycontrolunlockdevice)
- [`PlugPlayControlUserResponse`](#plugplaycontroluserresponse)
- [`PowerEvent`](#powerevent)
- [`TargetDeviceChangeEvent`](#targetdevicechangeevent)
- [`VetoEvent`](#vetoevent)

**Type Aliases**

- [`PLUGPLAY_CONTROL_CLASS`](#plugplay_control_class)
- [`PLUGPLAY_EVENT_CATEGORY`](#plugplay_event_category)
- [`PPLUGPLAY_CONTROL_CLASS`](#pplugplay_control_class)
- [`PPLUGPLAY_EVENT_BLOCK`](#pplugplay_event_block)
- [`PPLUGPLAY_EVENT_CATEGORY`](#pplugplay_event_category)

---

## ntapi::ntpnpapi::BlockedDriverEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::CustomDeviceEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::DeviceArrivalEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::DeviceClassChangeEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::DeviceInstallEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::HardwareProfileChangeEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::InvalidIDEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::MaxPlugEventCategory

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::MaxPlugPlayControl

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::NtDisableLastKnownGood

*Function*

```rust
fn NtDisableLastKnownGood() -> NTSTATUS
```



## ntapi::ntpnpapi::NtEnableLastKnownGood

*Function*

```rust
fn NtEnableLastKnownGood() -> NTSTATUS
```



## ntapi::ntpnpapi::NtGetPlugPlayEvent

*Function*

```rust
fn NtGetPlugPlayEvent(EventHandle: HANDLE, Context: PVOID, EventBlock: PPLUGPLAY_EVENT_BLOCK, EventBufferSize: ULONG) -> NTSTATUS
```



## ntapi::ntpnpapi::NtPlugPlayControl

*Function*

```rust
fn NtPlugPlayControl(PnPControlClass: PLUGPLAY_CONTROL_CLASS, PnPControlData: PVOID, PnPControlDataLength: ULONG) -> NTSTATUS
```



## ntapi::ntpnpapi::NtReplacePartitionUnit

*Function*

```rust
fn NtReplacePartitionUnit(TargetInstancePath: PUNICODE_STRING, SpareInstancePath: PUNICODE_STRING, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntpnpapi::NtSerializeBoot

*Function*

```rust
fn NtSerializeBoot() -> NTSTATUS
```



## ntapi::ntpnpapi::PLUGPLAY_CONTROL_CLASS

*Type Alias*: `u32`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK

*Struct*

**Fields:**
- `EventGuid: winapi::shared::guiddef::GUID`
- `EventCategory: PLUGPLAY_EVENT_CATEGORY`
- `Result: winapi::shared::ntdef::PULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `TotalSize: winapi::shared::ntdef::ULONG`
- `DeviceObject: winapi::shared::ntdef::PVOID`
- `u: PLUGPLAY_EVENT_BLOCK_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u

*Union*

**Fields:**
- `DeviceClass: PLUGPLAY_EVENT_BLOCK_u_DeviceClass`
- `TargetDevice: PLUGPLAY_EVENT_BLOCK_u_TargetDevice`
- `InstallDevice: PLUGPLAY_EVENT_BLOCK_u_InstallDevice`
- `CustomNotification: PLUGPLAY_EVENT_BLOCK_u_CustomNotification`
- `ProfileNotification: PLUGPLAY_EVENT_BLOCK_u_ProfileNotification`
- `PowerNotification: PLUGPLAY_EVENT_BLOCK_u_PowerNotification`
- `VetoNotification: PLUGPLAY_EVENT_BLOCK_u_VetoNotification`
- `BlockedDriverNotification: PLUGPLAY_EVENT_BLOCK_u_BlockedDriverNotification`
- `InvalidIDNotification: PLUGPLAY_EVENT_BLOCK_u_InvalidIDNotification`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_BlockedDriverNotification

*Struct*

**Fields:**
- `BlockedDriverGuid: winapi::shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_BlockedDriverNotification`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_CustomNotification

*Struct*

**Fields:**
- `NotificationStructure: winapi::shared::ntdef::PVOID`
- `DeviceIds: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_CustomNotification`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_DeviceClass

*Struct*

**Fields:**
- `ClassGuid: winapi::shared::guiddef::GUID`
- `SymbolicLinkName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_DeviceClass`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_InstallDevice

*Struct*

**Fields:**
- `DeviceId: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_InstallDevice`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_InvalidIDNotification

*Struct*

**Fields:**
- `ParentId: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_InvalidIDNotification`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_PowerNotification

*Struct*

**Fields:**
- `NotificationCode: winapi::shared::ntdef::ULONG`
- `NotificationData: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_PowerNotification`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_ProfileNotification

*Struct*

**Fields:**
- `Notification: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_ProfileNotification`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_TargetDevice

*Struct*

**Fields:**
- `DeviceIds: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_TargetDevice`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_BLOCK_u_VetoNotification

*Struct*

**Fields:**
- `VetoType: winapi::shared::cfg::PNP_VETO_TYPE`
- `DeviceIdVetoNameBuffer: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PLUGPLAY_EVENT_BLOCK_u_VetoNotification`



## ntapi::ntpnpapi::PLUGPLAY_EVENT_CATEGORY

*Type Alias*: `u32`



## ntapi::ntpnpapi::PPLUGPLAY_CONTROL_CLASS

*Type Alias*: `*mut PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PPLUGPLAY_EVENT_BLOCK

*Type Alias*: `*mut PLUGPLAY_EVENT_BLOCK`



## ntapi::ntpnpapi::PPLUGPLAY_EVENT_CATEGORY

*Type Alias*: `*mut PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::PlugPlayControlDeregisterDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlDeviceClassAssociation

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlDeviceStatus

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlEnumerateDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlGenerateLegacyDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlGetBlockedDriverList

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlGetDeviceDepth

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlGetDeviceInterfaceEnabled

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlGetInterfaceDeviceAlias

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlGetInterfaceDeviceList

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlGetRelatedDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlHaltDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlInitializeDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlProperty

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlQueryAndRemoveDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlQueryConflictList

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlQueryDeviceRelations

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlRegisterNewDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlResetDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlRetrieveDock

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlStartDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlTargetDeviceRelation

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlUnlockDevice

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PlugPlayControlUserResponse

*Constant*: `PLUGPLAY_CONTROL_CLASS`



## ntapi::ntpnpapi::PowerEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::TargetDeviceChangeEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



## ntapi::ntpnpapi::VetoEvent

*Constant*: `PLUGPLAY_EVENT_CATEGORY`



