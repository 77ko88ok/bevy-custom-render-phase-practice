**winapi > shared > evntprov**

# Module: shared::evntprov

## Contents

**Structs**

- [`EVENT_DATA_DESCRIPTOR`](#event_data_descriptor)
- [`EVENT_DATA_DESCRIPTOR_u`](#event_data_descriptor_u)
- [`EVENT_DATA_DESCRIPTOR_u_s`](#event_data_descriptor_u_s)
- [`EVENT_DESCRIPTOR`](#event_descriptor)
- [`EVENT_FILTER_DESCRIPTOR`](#event_filter_descriptor)
- [`EVENT_FILTER_EVENT_ID`](#event_filter_event_id)
- [`EVENT_FILTER_EVENT_NAME`](#event_filter_event_name)
- [`EVENT_FILTER_HEADER`](#event_filter_header)
- [`EVENT_FILTER_LEVEL_KW`](#event_filter_level_kw)

**Functions**

- [`EventActivityIdControl`](#eventactivityidcontrol)
- [`EventDataDescCreate`](#eventdatadesccreate)
- [`EventDescCreate`](#eventdesccreate)
- [`EventDescGetChannel`](#eventdescgetchannel)
- [`EventDescGetId`](#eventdescgetid)
- [`EventDescGetKeyword`](#eventdescgetkeyword)
- [`EventDescGetLevel`](#eventdescgetlevel)
- [`EventDescGetOpcode`](#eventdescgetopcode)
- [`EventDescGetTask`](#eventdescgettask)
- [`EventDescGetVersion`](#eventdescgetversion)
- [`EventDescOrKeyword`](#eventdescorkeyword)
- [`EventDescSetChannel`](#eventdescsetchannel)
- [`EventDescSetId`](#eventdescsetid)
- [`EventDescSetKeyword`](#eventdescsetkeyword)
- [`EventDescSetLevel`](#eventdescsetlevel)
- [`EventDescSetOpcode`](#eventdescsetopcode)
- [`EventDescSetTask`](#eventdescsettask)
- [`EventDescSetVersion`](#eventdescsetversion)
- [`EventDescZero`](#eventdesczero)
- [`EventEnabled`](#eventenabled)
- [`EventProviderEnabled`](#eventproviderenabled)
- [`EventRegister`](#eventregister)
- [`EventSetInformation`](#eventsetinformation)
- [`EventUnregister`](#eventunregister)
- [`EventWrite`](#eventwrite)
- [`EventWriteEx`](#eventwriteex)
- [`EventWriteString`](#eventwritestring)
- [`EventWriteTransfer`](#eventwritetransfer)

**Constants**

- [`EVENT_ACTIVITY_CTRL_CREATE_ID`](#event_activity_ctrl_create_id)
- [`EVENT_ACTIVITY_CTRL_CREATE_SET_ID`](#event_activity_ctrl_create_set_id)
- [`EVENT_ACTIVITY_CTRL_GET_ID`](#event_activity_ctrl_get_id)
- [`EVENT_ACTIVITY_CTRL_GET_SET_ID`](#event_activity_ctrl_get_set_id)
- [`EVENT_ACTIVITY_CTRL_SET_ID`](#event_activity_ctrl_set_id)
- [`EVENT_DATA_DESCRIPTOR_TYPE_EVENT_METADATA`](#event_data_descriptor_type_event_metadata)
- [`EVENT_DATA_DESCRIPTOR_TYPE_NONE`](#event_data_descriptor_type_none)
- [`EVENT_DATA_DESCRIPTOR_TYPE_PROVIDER_METADATA`](#event_data_descriptor_type_provider_metadata)
- [`EVENT_DATA_DESCRIPTOR_TYPE_TIMESTAMP_OVERRIDE`](#event_data_descriptor_type_timestamp_override)
- [`EVENT_FILTER_TYPE_EVENT_ID`](#event_filter_type_event_id)
- [`EVENT_FILTER_TYPE_EVENT_NAME`](#event_filter_type_event_name)
- [`EVENT_FILTER_TYPE_EXECUTABLE_NAME`](#event_filter_type_executable_name)
- [`EVENT_FILTER_TYPE_NONE`](#event_filter_type_none)
- [`EVENT_FILTER_TYPE_PACKAGE_APP_ID`](#event_filter_type_package_app_id)
- [`EVENT_FILTER_TYPE_PACKAGE_ID`](#event_filter_type_package_id)
- [`EVENT_FILTER_TYPE_PAYLOAD`](#event_filter_type_payload)
- [`EVENT_FILTER_TYPE_PID`](#event_filter_type_pid)
- [`EVENT_FILTER_TYPE_SCHEMATIZED`](#event_filter_type_schematized)
- [`EVENT_FILTER_TYPE_STACKWALK`](#event_filter_type_stackwalk)
- [`EVENT_FILTER_TYPE_STACKWALK_LEVEL_KW`](#event_filter_type_stackwalk_level_kw)
- [`EVENT_FILTER_TYPE_STACKWALK_NAME`](#event_filter_type_stackwalk_name)
- [`EVENT_FILTER_TYPE_SYSTEM_FLAGS`](#event_filter_type_system_flags)
- [`EVENT_FILTER_TYPE_TRACEHANDLE`](#event_filter_type_tracehandle)
- [`EVENT_MAX_LEVEL`](#event_max_level)
- [`EVENT_MIN_LEVEL`](#event_min_level)
- [`EVENT_WRITE_FLAG_INPRIVATE`](#event_write_flag_inprivate)
- [`EVENT_WRITE_FLAG_NO_FAULTING`](#event_write_flag_no_faulting)
- [`EventProviderBinaryTrackInfo`](#eventproviderbinarytrackinfo)
- [`EventProviderSetReserved1`](#eventprovidersetreserved1)
- [`EventProviderSetTraits`](#eventprovidersettraits)
- [`EventProviderUseDescriptorType`](#eventproviderusedescriptortype)
- [`MAX_EVENT_DATA_DESCRIPTORS`](#max_event_data_descriptors)
- [`MAX_EVENT_FILTERS_COUNT`](#max_event_filters_count)
- [`MAX_EVENT_FILTER_DATA_SIZE`](#max_event_filter_data_size)
- [`MAX_EVENT_FILTER_EVENT_ID_COUNT`](#max_event_filter_event_id_count)
- [`MAX_EVENT_FILTER_EVENT_NAME_SIZE`](#max_event_filter_event_name_size)
- [`MAX_EVENT_FILTER_PAYLOAD_SIZE`](#max_event_filter_payload_size)
- [`MAX_EVENT_FILTER_PID_COUNT`](#max_event_filter_pid_count)
- [`MaxEventInfo`](#maxeventinfo)

**Type Aliases**

- [`EVENT_INFO_CLASS`](#event_info_class)
- [`PCEVENT_DESCRIPTOR`](#pcevent_descriptor)
- [`PENABLECALLBACK`](#penablecallback)
- [`PEVENT_DATA_DESCRIPTOR`](#pevent_data_descriptor)
- [`PEVENT_DESCRIPTOR`](#pevent_descriptor)
- [`PEVENT_FILTER_DESCRIPTOR`](#pevent_filter_descriptor)
- [`PEVENT_FILTER_EVENT_ID`](#pevent_filter_event_id)
- [`PEVENT_FILTER_EVENT_NAME`](#pevent_filter_event_name)
- [`PEVENT_FILTER_HEADER`](#pevent_filter_header)
- [`PREGHANDLE`](#preghandle)
- [`REGHANDLE`](#reghandle)

---

## winapi::shared::evntprov::EVENT_ACTIVITY_CTRL_CREATE_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_ACTIVITY_CTRL_CREATE_SET_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_ACTIVITY_CTRL_GET_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_ACTIVITY_CTRL_GET_SET_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_ACTIVITY_CTRL_SET_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_DATA_DESCRIPTOR

*Struct*

**Fields:**
- `Ptr: um::winnt::ULONGLONG`
- `Size: shared::minwindef::ULONG`
- `u: EVENT_DATA_DESCRIPTOR_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_DATA_DESCRIPTOR`



## winapi::shared::evntprov::EVENT_DATA_DESCRIPTOR_TYPE_EVENT_METADATA

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntprov::EVENT_DATA_DESCRIPTOR_TYPE_NONE

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntprov::EVENT_DATA_DESCRIPTOR_TYPE_PROVIDER_METADATA

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntprov::EVENT_DATA_DESCRIPTOR_TYPE_TIMESTAMP_OVERRIDE

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntprov::EVENT_DATA_DESCRIPTOR_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Reserved(self: &Self) -> &ULONG`
- `fn Reserved_mut(self: & mut Self) -> & mut ULONG`
- `fn s(self: &Self) -> &EVENT_DATA_DESCRIPTOR_u_s`
- `fn s_mut(self: & mut Self) -> & mut EVENT_DATA_DESCRIPTOR_u_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_DATA_DESCRIPTOR_u`



## winapi::shared::evntprov::EVENT_DATA_DESCRIPTOR_u_s

*Struct*

**Fields:**
- `Type: shared::minwindef::UCHAR`
- `Reserved1: shared::minwindef::UCHAR`
- `Reserved2: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_DATA_DESCRIPTOR_u_s`



## winapi::shared::evntprov::EVENT_DESCRIPTOR

*Struct*

**Fields:**
- `Id: shared::minwindef::USHORT`
- `Version: shared::minwindef::UCHAR`
- `Channel: shared::minwindef::UCHAR`
- `Level: shared::minwindef::UCHAR`
- `Opcode: shared::minwindef::UCHAR`
- `Task: shared::minwindef::USHORT`
- `Keyword: um::winnt::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_DESCRIPTOR`



## winapi::shared::evntprov::EVENT_FILTER_DESCRIPTOR

*Struct*

**Fields:**
- `Ptr: um::winnt::ULONGLONG`
- `Size: shared::minwindef::ULONG`
- `Type: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_FILTER_DESCRIPTOR`



## winapi::shared::evntprov::EVENT_FILTER_EVENT_ID

*Struct*

**Fields:**
- `FilterIn: um::winnt::BOOLEAN`
- `Reserved: shared::minwindef::UCHAR`
- `Count: shared::minwindef::USHORT`
- `Events: [shared::minwindef::USHORT; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_FILTER_EVENT_ID`



## winapi::shared::evntprov::EVENT_FILTER_EVENT_NAME

*Struct*

**Fields:**
- `MatchAnyKeyword: um::winnt::ULONGLONG`
- `MatchAllKeyword: um::winnt::ULONGLONG`
- `Level: shared::minwindef::UCHAR`
- `FilterIn: um::winnt::BOOLEAN`
- `NameCount: shared::minwindef::USHORT`
- `Names: [shared::minwindef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_FILTER_EVENT_NAME`



## winapi::shared::evntprov::EVENT_FILTER_HEADER

*Struct*

**Fields:**
- `Id: shared::minwindef::USHORT`
- `Version: shared::minwindef::UCHAR`
- `Reserved: [shared::minwindef::UCHAR; 5]`
- `InstanceId: um::winnt::ULONGLONG`
- `Size: shared::minwindef::ULONG`
- `NextOffset: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_FILTER_HEADER`



## winapi::shared::evntprov::EVENT_FILTER_LEVEL_KW

*Struct*

**Fields:**
- `MatchAnyKeyword: um::winnt::ULONGLONG`
- `MatchAllKeyword: um::winnt::ULONGLONG`
- `Level: shared::minwindef::UCHAR`
- `FilterIn: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_FILTER_LEVEL_KW`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_EVENT_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_EVENT_NAME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_EXECUTABLE_NAME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_NONE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_PACKAGE_APP_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_PACKAGE_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_PAYLOAD

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_PID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_SCHEMATIZED

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_STACKWALK

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_STACKWALK_LEVEL_KW

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_STACKWALK_NAME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_SYSTEM_FLAGS

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_FILTER_TYPE_TRACEHANDLE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_INFO_CLASS

*Type Alias*: `u32`



## winapi::shared::evntprov::EVENT_MAX_LEVEL

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntprov::EVENT_MIN_LEVEL

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntprov::EVENT_WRITE_FLAG_INPRIVATE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EVENT_WRITE_FLAG_NO_FAULTING

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntprov::EventActivityIdControl

*Function*

```rust
fn EventActivityIdControl(ControlCode: ULONG, ActivityId: LPGUID) -> ULONG
```



## winapi::shared::evntprov::EventDataDescCreate

*Function*

```rust
fn EventDataDescCreate(EventDataDescriptor: PEVENT_DATA_DESCRIPTOR, DataPtr: *const um::winnt::VOID, DataSize: shared::minwindef::ULONG)
```



## winapi::shared::evntprov::EventDescCreate

*Function*

```rust
fn EventDescCreate(EventDescriptor: PEVENT_DESCRIPTOR, Id: shared::minwindef::USHORT, Version: shared::minwindef::UCHAR, Channel: shared::minwindef::UCHAR, Level: shared::minwindef::UCHAR, Task: shared::minwindef::USHORT, Opcode: shared::minwindef::UCHAR, Keyword: um::winnt::ULONGLONG)
```



## winapi::shared::evntprov::EventDescGetChannel

*Function*

```rust
fn EventDescGetChannel(EventDescriptor: PCEVENT_DESCRIPTOR) -> shared::minwindef::UCHAR
```



## winapi::shared::evntprov::EventDescGetId

*Function*

```rust
fn EventDescGetId(EventDescriptor: PCEVENT_DESCRIPTOR) -> shared::minwindef::USHORT
```



## winapi::shared::evntprov::EventDescGetKeyword

*Function*

```rust
fn EventDescGetKeyword(EventDescriptor: PCEVENT_DESCRIPTOR) -> um::winnt::ULONGLONG
```



## winapi::shared::evntprov::EventDescGetLevel

*Function*

```rust
fn EventDescGetLevel(EventDescriptor: PCEVENT_DESCRIPTOR) -> shared::minwindef::UCHAR
```



## winapi::shared::evntprov::EventDescGetOpcode

*Function*

```rust
fn EventDescGetOpcode(EventDescriptor: PCEVENT_DESCRIPTOR) -> shared::minwindef::UCHAR
```



## winapi::shared::evntprov::EventDescGetTask

*Function*

```rust
fn EventDescGetTask(EventDescriptor: PCEVENT_DESCRIPTOR) -> shared::minwindef::USHORT
```



## winapi::shared::evntprov::EventDescGetVersion

*Function*

```rust
fn EventDescGetVersion(EventDescriptor: PCEVENT_DESCRIPTOR) -> shared::minwindef::UCHAR
```



## winapi::shared::evntprov::EventDescOrKeyword

*Function*

```rust
fn EventDescOrKeyword(EventDescriptor: PEVENT_DESCRIPTOR, Keyword: um::winnt::ULONGLONG) -> PEVENT_DESCRIPTOR
```



## winapi::shared::evntprov::EventDescSetChannel

*Function*

```rust
fn EventDescSetChannel(EventDescriptor: PEVENT_DESCRIPTOR, Channel: shared::minwindef::UCHAR) -> PEVENT_DESCRIPTOR
```



## winapi::shared::evntprov::EventDescSetId

*Function*

```rust
fn EventDescSetId(EventDescriptor: PEVENT_DESCRIPTOR, Id: shared::minwindef::USHORT) -> PEVENT_DESCRIPTOR
```



## winapi::shared::evntprov::EventDescSetKeyword

*Function*

```rust
fn EventDescSetKeyword(EventDescriptor: PEVENT_DESCRIPTOR, Keyword: um::winnt::ULONGLONG) -> PEVENT_DESCRIPTOR
```



## winapi::shared::evntprov::EventDescSetLevel

*Function*

```rust
fn EventDescSetLevel(EventDescriptor: PEVENT_DESCRIPTOR, Level: shared::minwindef::UCHAR) -> PEVENT_DESCRIPTOR
```



## winapi::shared::evntprov::EventDescSetOpcode

*Function*

```rust
fn EventDescSetOpcode(EventDescriptor: PEVENT_DESCRIPTOR, Opcode: shared::minwindef::UCHAR) -> PEVENT_DESCRIPTOR
```



## winapi::shared::evntprov::EventDescSetTask

*Function*

```rust
fn EventDescSetTask(EventDescriptor: PEVENT_DESCRIPTOR, Task: shared::minwindef::USHORT) -> PEVENT_DESCRIPTOR
```



## winapi::shared::evntprov::EventDescSetVersion

*Function*

```rust
fn EventDescSetVersion(EventDescriptor: PEVENT_DESCRIPTOR, Version: shared::minwindef::UCHAR) -> PEVENT_DESCRIPTOR
```



## winapi::shared::evntprov::EventDescZero

*Function*

```rust
fn EventDescZero(EventDescriptor: PEVENT_DESCRIPTOR)
```



## winapi::shared::evntprov::EventEnabled

*Function*

```rust
fn EventEnabled(RegHandle: REGHANDLE, EventDescriptor: PCEVENT_DESCRIPTOR) -> BOOLEAN
```



## winapi::shared::evntprov::EventProviderBinaryTrackInfo

*Constant*: `EVENT_INFO_CLASS`



## winapi::shared::evntprov::EventProviderEnabled

*Function*

```rust
fn EventProviderEnabled(RegHandle: REGHANDLE, Level: UCHAR, Keyword: ULONGLONG) -> BOOLEAN
```



## winapi::shared::evntprov::EventProviderSetReserved1

*Constant*: `EVENT_INFO_CLASS`



## winapi::shared::evntprov::EventProviderSetTraits

*Constant*: `EVENT_INFO_CLASS`



## winapi::shared::evntprov::EventProviderUseDescriptorType

*Constant*: `EVENT_INFO_CLASS`



## winapi::shared::evntprov::EventRegister

*Function*

```rust
fn EventRegister(ProviderId: LPCGUID, EnableCallback: PENABLECALLBACK, CallbackContext: PVOID, RegHandle: PREGHANDLE) -> ULONG
```



## winapi::shared::evntprov::EventSetInformation

*Function*

```rust
fn EventSetInformation(RegHandle: REGHANDLE, InformationClass: EVENT_INFO_CLASS, EventInformation: PVOID, InformationLength: ULONG) -> ULONG
```



## winapi::shared::evntprov::EventUnregister

*Function*

```rust
fn EventUnregister(RegHandle: REGHANDLE) -> ULONG
```



## winapi::shared::evntprov::EventWrite

*Function*

```rust
fn EventWrite(RegHandle: REGHANDLE, EventDescriptor: PCEVENT_DESCRIPTOR, UserDataCount: ULONG, UserData: PEVENT_DATA_DESCRIPTOR) -> ULONG
```



## winapi::shared::evntprov::EventWriteEx

*Function*

```rust
fn EventWriteEx(RegHandle: REGHANDLE, EventDescriptor: PCEVENT_DESCRIPTOR, Filter: ULONG64, Flags: ULONG, ActivityId: LPCGUID, RelatedActivityId: LPCGUID, UserDataCount: ULONG, UserData: PEVENT_DATA_DESCRIPTOR) -> ULONG
```



## winapi::shared::evntprov::EventWriteString

*Function*

```rust
fn EventWriteString(RegHandle: REGHANDLE, Level: UCHAR, Keyword: ULONGLONG, EventString: PCWSTR) -> ULONG
```



## winapi::shared::evntprov::EventWriteTransfer

*Function*

```rust
fn EventWriteTransfer(RegHandle: REGHANDLE, EventDescriptor: PCEVENT_DESCRIPTOR, ActivityId: LPCGUID, RelatedActivityId: LPCGUID, UserDataCount: ULONG, UserData: PEVENT_DATA_DESCRIPTOR) -> ULONG
```



## winapi::shared::evntprov::MAX_EVENT_DATA_DESCRIPTORS

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntprov::MAX_EVENT_FILTERS_COUNT

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntprov::MAX_EVENT_FILTER_DATA_SIZE

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntprov::MAX_EVENT_FILTER_EVENT_ID_COUNT

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntprov::MAX_EVENT_FILTER_EVENT_NAME_SIZE

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntprov::MAX_EVENT_FILTER_PAYLOAD_SIZE

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntprov::MAX_EVENT_FILTER_PID_COUNT

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntprov::MaxEventInfo

*Constant*: `EVENT_INFO_CLASS`



## winapi::shared::evntprov::PCEVENT_DESCRIPTOR

*Type Alias*: `*const EVENT_DESCRIPTOR`



## winapi::shared::evntprov::PENABLECALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::shared::evntprov::PEVENT_DATA_DESCRIPTOR

*Type Alias*: `*mut EVENT_DATA_DESCRIPTOR`



## winapi::shared::evntprov::PEVENT_DESCRIPTOR

*Type Alias*: `*mut EVENT_DESCRIPTOR`



## winapi::shared::evntprov::PEVENT_FILTER_DESCRIPTOR

*Type Alias*: `*mut EVENT_FILTER_DESCRIPTOR`



## winapi::shared::evntprov::PEVENT_FILTER_EVENT_ID

*Type Alias*: `*mut EVENT_FILTER_EVENT_ID`



## winapi::shared::evntprov::PEVENT_FILTER_EVENT_NAME

*Type Alias*: `*mut EVENT_FILTER_EVENT_NAME`



## winapi::shared::evntprov::PEVENT_FILTER_HEADER

*Type Alias*: `*mut EVENT_FILTER_HEADER`



## winapi::shared::evntprov::PREGHANDLE

*Type Alias*: `*mut REGHANDLE`



## winapi::shared::evntprov::REGHANDLE

*Type Alias*: `um::winnt::ULONGLONG`



