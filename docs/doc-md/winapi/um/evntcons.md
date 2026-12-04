**winapi > um > evntcons**

# Module: um::evntcons

## Contents

**Structs**

- [`EVENT_EXTENDED_ITEM_EVENT_KEY`](#event_extended_item_event_key)
- [`EVENT_EXTENDED_ITEM_INSTANCE`](#event_extended_item_instance)
- [`EVENT_EXTENDED_ITEM_PEBS_INDEX`](#event_extended_item_pebs_index)
- [`EVENT_EXTENDED_ITEM_PMC_COUNTERS`](#event_extended_item_pmc_counters)
- [`EVENT_EXTENDED_ITEM_PROCESS_START_KEY`](#event_extended_item_process_start_key)
- [`EVENT_EXTENDED_ITEM_RELATED_ACTIVITYID`](#event_extended_item_related_activityid)
- [`EVENT_EXTENDED_ITEM_STACK_TRACE32`](#event_extended_item_stack_trace32)
- [`EVENT_EXTENDED_ITEM_STACK_TRACE64`](#event_extended_item_stack_trace64)
- [`EVENT_EXTENDED_ITEM_TS_ID`](#event_extended_item_ts_id)
- [`EVENT_HEADER`](#event_header)
- [`EVENT_HEADER_EXTENDED_DATA_ITEM`](#event_header_extended_data_item)
- [`EVENT_HEADER_EXTENDED_DATA_ITEM_s`](#event_header_extended_data_item_s)
- [`EVENT_HEADER_u`](#event_header_u)
- [`EVENT_HEADER_u_s`](#event_header_u_s)
- [`EVENT_RECORD`](#event_record)

**Functions**

- [`EtwGetTraitFromProviderTraits`](#etwgettraitfromprovidertraits)
- [`EventAccessControl`](#eventaccesscontrol)
- [`EventAccessQuery`](#eventaccessquery)
- [`EventAccessRemove`](#eventaccessremove)
- [`GetEventProcessorIndex`](#geteventprocessorindex)

**Constants**

- [`EVENT_ENABLE_PROPERTY_ENABLE_KEYWORD_0`](#event_enable_property_enable_keyword_0)
- [`EVENT_ENABLE_PROPERTY_EVENT_KEY`](#event_enable_property_event_key)
- [`EVENT_ENABLE_PROPERTY_EXCLUDE_INPRIVATE`](#event_enable_property_exclude_inprivate)
- [`EVENT_ENABLE_PROPERTY_IGNORE_KEYWORD_0`](#event_enable_property_ignore_keyword_0)
- [`EVENT_ENABLE_PROPERTY_PROCESS_START_KEY`](#event_enable_property_process_start_key)
- [`EVENT_ENABLE_PROPERTY_PROVIDER_GROUP`](#event_enable_property_provider_group)
- [`EVENT_ENABLE_PROPERTY_PSM_KEY`](#event_enable_property_psm_key)
- [`EVENT_ENABLE_PROPERTY_SID`](#event_enable_property_sid)
- [`EVENT_ENABLE_PROPERTY_STACK_TRACE`](#event_enable_property_stack_trace)
- [`EVENT_ENABLE_PROPERTY_TS_ID`](#event_enable_property_ts_id)
- [`EVENT_HEADER_EXT_TYPE_CONTROL_GUID`](#event_header_ext_type_control_guid)
- [`EVENT_HEADER_EXT_TYPE_EVENT_KEY`](#event_header_ext_type_event_key)
- [`EVENT_HEADER_EXT_TYPE_EVENT_SCHEMA_TL`](#event_header_ext_type_event_schema_tl)
- [`EVENT_HEADER_EXT_TYPE_INSTANCE_INFO`](#event_header_ext_type_instance_info)
- [`EVENT_HEADER_EXT_TYPE_MAX`](#event_header_ext_type_max)
- [`EVENT_HEADER_EXT_TYPE_PEBS_INDEX`](#event_header_ext_type_pebs_index)
- [`EVENT_HEADER_EXT_TYPE_PMC_COUNTERS`](#event_header_ext_type_pmc_counters)
- [`EVENT_HEADER_EXT_TYPE_PROCESS_START_KEY`](#event_header_ext_type_process_start_key)
- [`EVENT_HEADER_EXT_TYPE_PROV_TRAITS`](#event_header_ext_type_prov_traits)
- [`EVENT_HEADER_EXT_TYPE_PSM_KEY`](#event_header_ext_type_psm_key)
- [`EVENT_HEADER_EXT_TYPE_RELATED_ACTIVITYID`](#event_header_ext_type_related_activityid)
- [`EVENT_HEADER_EXT_TYPE_SID`](#event_header_ext_type_sid)
- [`EVENT_HEADER_EXT_TYPE_STACK_TRACE32`](#event_header_ext_type_stack_trace32)
- [`EVENT_HEADER_EXT_TYPE_STACK_TRACE64`](#event_header_ext_type_stack_trace64)
- [`EVENT_HEADER_EXT_TYPE_TS_ID`](#event_header_ext_type_ts_id)
- [`EVENT_HEADER_FLAG_32_BIT_HEADER`](#event_header_flag_32_bit_header)
- [`EVENT_HEADER_FLAG_64_BIT_HEADER`](#event_header_flag_64_bit_header)
- [`EVENT_HEADER_FLAG_CLASSIC_HEADER`](#event_header_flag_classic_header)
- [`EVENT_HEADER_FLAG_EXTENDED_INFO`](#event_header_flag_extended_info)
- [`EVENT_HEADER_FLAG_NO_CPUTIME`](#event_header_flag_no_cputime)
- [`EVENT_HEADER_FLAG_PRIVATE_SESSION`](#event_header_flag_private_session)
- [`EVENT_HEADER_FLAG_PROCESSOR_INDEX`](#event_header_flag_processor_index)
- [`EVENT_HEADER_FLAG_STRING_ONLY`](#event_header_flag_string_only)
- [`EVENT_HEADER_FLAG_TRACE_MESSAGE`](#event_header_flag_trace_message)
- [`EVENT_HEADER_PROPERTY_FORWARDED_XML`](#event_header_property_forwarded_xml)
- [`EVENT_HEADER_PROPERTY_LEGACY_EVENTLOG`](#event_header_property_legacy_eventlog)
- [`EVENT_HEADER_PROPERTY_RELOGGABLE`](#event_header_property_reloggable)
- [`EVENT_HEADER_PROPERTY_XML`](#event_header_property_xml)
- [`EtwProviderTraitDecodeGuid`](#etwprovidertraitdecodeguid)
- [`EtwProviderTraitTypeGroup`](#etwprovidertraittypegroup)
- [`EtwProviderTraitTypeMax`](#etwprovidertraittypemax)
- [`EventSecurityAddDACL`](#eventsecurityadddacl)
- [`EventSecurityAddSACL`](#eventsecurityaddsacl)
- [`EventSecurityMax`](#eventsecuritymax)
- [`EventSecuritySetDACL`](#eventsecuritysetdacl)
- [`EventSecuritySetSACL`](#eventsecuritysetsacl)
- [`PROCESS_TRACE_MODE_EVENT_RECORD`](#process_trace_mode_event_record)
- [`PROCESS_TRACE_MODE_RAW_TIMESTAMP`](#process_trace_mode_raw_timestamp)
- [`PROCESS_TRACE_MODE_REAL_TIME`](#process_trace_mode_real_time)

**Type Aliases**

- [`ETW_PROVIDER_TRAIT_TYPE`](#etw_provider_trait_type)
- [`EVENTSECURITYOPERATION`](#eventsecurityoperation)
- [`PCEVENT_RECORD`](#pcevent_record)
- [`PEVENT_EXTENDED_ITEM_EVENT_KEY`](#pevent_extended_item_event_key)
- [`PEVENT_EXTENDED_ITEM_INSTANCE`](#pevent_extended_item_instance)
- [`PEVENT_EXTENDED_ITEM_PEBS_INDEX`](#pevent_extended_item_pebs_index)
- [`PEVENT_EXTENDED_ITEM_PMC_COUNTERS`](#pevent_extended_item_pmc_counters)
- [`PEVENT_EXTENDED_ITEM_PROCESS_START_KEY`](#pevent_extended_item_process_start_key)
- [`PEVENT_EXTENDED_ITEM_RELATED_ACTIVITYID`](#pevent_extended_item_related_activityid)
- [`PEVENT_EXTENDED_ITEM_STACK_TRACE32`](#pevent_extended_item_stack_trace32)
- [`PEVENT_EXTENDED_ITEM_STACK_TRACE64`](#pevent_extended_item_stack_trace64)
- [`PEVENT_EXTENDED_ITEM_TS_ID`](#pevent_extended_item_ts_id)
- [`PEVENT_HEADER`](#pevent_header)
- [`PEVENT_HEADER_EXTENDED_DATA_ITEM`](#pevent_header_extended_data_item)
- [`PEVENT_RECORD`](#pevent_record)

---

## winapi::um::evntcons::ETW_PROVIDER_TRAIT_TYPE

*Type Alias*: `u32`



## winapi::um::evntcons::EVENTSECURITYOPERATION

*Type Alias*: `u32`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_ENABLE_KEYWORD_0

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_EVENT_KEY

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_EXCLUDE_INPRIVATE

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_IGNORE_KEYWORD_0

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_PROCESS_START_KEY

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_PROVIDER_GROUP

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_PSM_KEY

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_SID

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_STACK_TRACE

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_ENABLE_PROPERTY_TS_ID

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_EVENT_KEY

*Struct*

**Fields:**
- `Key: shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_EVENT_KEY`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_INSTANCE

*Struct*

**Fields:**
- `InstanceId: shared::minwindef::ULONG`
- `ParentInstanceId: shared::minwindef::ULONG`
- `ParentGuid: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_INSTANCE`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_PEBS_INDEX

*Struct*

**Fields:**
- `PebsIndex: shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_PEBS_INDEX`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_PMC_COUNTERS

*Struct*

**Fields:**
- `Counter: [shared::basetsd::ULONG64; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_PMC_COUNTERS`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_PROCESS_START_KEY

*Struct*

**Fields:**
- `ProcessStartKey: shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_PROCESS_START_KEY`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_RELATED_ACTIVITYID

*Struct*

**Fields:**
- `RelatedActivityId: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_RELATED_ACTIVITYID`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_STACK_TRACE32

*Struct*

**Fields:**
- `MatchId: shared::basetsd::ULONG64`
- `Address: [shared::minwindef::ULONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_STACK_TRACE32`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_STACK_TRACE64

*Struct*

**Fields:**
- `MatchId: shared::basetsd::ULONG64`
- `Address: [shared::basetsd::ULONG64; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_STACK_TRACE64`



## winapi::um::evntcons::EVENT_EXTENDED_ITEM_TS_ID

*Struct*

**Fields:**
- `SessionId: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_EXTENDED_ITEM_TS_ID`



## winapi::um::evntcons::EVENT_HEADER

*Struct*

**Fields:**
- `Size: shared::minwindef::USHORT`
- `HeaderType: shared::minwindef::USHORT`
- `Flags: shared::minwindef::USHORT`
- `EventProperty: shared::minwindef::USHORT`
- `ThreadId: shared::minwindef::ULONG`
- `ProcessId: shared::minwindef::ULONG`
- `TimeStamp: um::winnt::LARGE_INTEGER`
- `ProviderId: shared::guiddef::GUID`
- `EventDescriptor: shared::evntprov::EVENT_DESCRIPTOR`
- `u: EVENT_HEADER_u`
- `ActivityId: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_HEADER`



## winapi::um::evntcons::EVENT_HEADER_EXTENDED_DATA_ITEM

*Struct*

**Fields:**
- `Reserved1: shared::minwindef::USHORT`
- `ExtType: shared::minwindef::USHORT`
- `s: EVENT_HEADER_EXTENDED_DATA_ITEM_s`
- `DataSize: shared::minwindef::USHORT`
- `DataPtr: um::winnt::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_HEADER_EXTENDED_DATA_ITEM`



## winapi::um::evntcons::EVENT_HEADER_EXTENDED_DATA_ITEM_s

*Struct*

**Fields:**
- `bitfield: shared::minwindef::USHORT`

**Methods:**

- `fn Linkage(self: &Self) -> USHORT`
- `fn set_Linkage(self: & mut Self, val: USHORT)`
- `fn Reserved2(self: &Self) -> USHORT`
- `fn set_Reserved2(self: & mut Self, val: USHORT)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_HEADER_EXTENDED_DATA_ITEM_s`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_CONTROL_GUID

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_EVENT_KEY

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_EVENT_SCHEMA_TL

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_INSTANCE_INFO

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_MAX

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_PEBS_INDEX

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_PMC_COUNTERS

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_PROCESS_START_KEY

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_PROV_TRAITS

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_PSM_KEY

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_RELATED_ACTIVITYID

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_SID

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_STACK_TRACE32

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_STACK_TRACE64

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_EXT_TYPE_TS_ID

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_32_BIT_HEADER

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_64_BIT_HEADER

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_CLASSIC_HEADER

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_EXTENDED_INFO

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_NO_CPUTIME

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_PRIVATE_SESSION

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_PROCESSOR_INDEX

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_STRING_ONLY

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_FLAG_TRACE_MESSAGE

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_PROPERTY_FORWARDED_XML

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_PROPERTY_LEGACY_EVENTLOG

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_PROPERTY_RELOGGABLE

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_PROPERTY_XML

*Constant*: `shared::minwindef::USHORT`



## winapi::um::evntcons::EVENT_HEADER_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &EVENT_HEADER_u_s`
- `fn s_mut(self: & mut Self) -> & mut EVENT_HEADER_u_s`
- `fn ProcessorTime(self: &Self) -> &ULONG64`
- `fn ProcessorTime_mut(self: & mut Self) -> & mut ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_HEADER_u`



## winapi::um::evntcons::EVENT_HEADER_u_s

*Struct*

**Fields:**
- `KernelTime: shared::minwindef::ULONG`
- `UserTime: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_HEADER_u_s`



## winapi::um::evntcons::EVENT_RECORD

*Struct*

**Fields:**
- `EventHeader: EVENT_HEADER`
- `BufferContext: shared::evntrace::ETW_BUFFER_CONTEXT`
- `ExtendedDataCount: shared::minwindef::USHORT`
- `UserDataLength: shared::minwindef::USHORT`
- `ExtendedData: PEVENT_HEADER_EXTENDED_DATA_ITEM`
- `UserData: um::winnt::PVOID`
- `UserContext: um::winnt::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_RECORD`



## winapi::um::evntcons::EtwGetTraitFromProviderTraits

*Function*

```rust
fn EtwGetTraitFromProviderTraits(ProviderTraits: um::winnt::PVOID, TraitType: shared::minwindef::UCHAR, Trait: *mut um::winnt::PVOID, Size: shared::minwindef::PUSHORT)
```



## winapi::um::evntcons::EtwProviderTraitDecodeGuid

*Constant*: `ETW_PROVIDER_TRAIT_TYPE`



## winapi::um::evntcons::EtwProviderTraitTypeGroup

*Constant*: `ETW_PROVIDER_TRAIT_TYPE`



## winapi::um::evntcons::EtwProviderTraitTypeMax

*Constant*: `ETW_PROVIDER_TRAIT_TYPE`



## winapi::um::evntcons::EventAccessControl

*Function*

```rust
fn EventAccessControl(Guid: LPGUID, Operation: ULONG, Sid: PSID, Rights: ULONG, AllowOrDeny: BOOLEAN) -> ULONG
```



## winapi::um::evntcons::EventAccessQuery

*Function*

```rust
fn EventAccessQuery(Guid: LPGUID, Buffer: PSECURITY_DESCRIPTOR, BufferSize: PULONG) -> ULONG
```



## winapi::um::evntcons::EventAccessRemove

*Function*

```rust
fn EventAccessRemove(Guid: LPGUID) -> ULONG
```



## winapi::um::evntcons::EventSecurityAddDACL

*Constant*: `EVENTSECURITYOPERATION`



## winapi::um::evntcons::EventSecurityAddSACL

*Constant*: `EVENTSECURITYOPERATION`



## winapi::um::evntcons::EventSecurityMax

*Constant*: `EVENTSECURITYOPERATION`



## winapi::um::evntcons::EventSecuritySetDACL

*Constant*: `EVENTSECURITYOPERATION`



## winapi::um::evntcons::EventSecuritySetSACL

*Constant*: `EVENTSECURITYOPERATION`



## winapi::um::evntcons::GetEventProcessorIndex

*Function*

```rust
fn GetEventProcessorIndex(EventRecord: PCEVENT_RECORD) -> shared::minwindef::ULONG
```



## winapi::um::evntcons::PCEVENT_RECORD

*Type Alias*: `*const EVENT_RECORD`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_EVENT_KEY

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_EVENT_KEY`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_INSTANCE

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_INSTANCE`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_PEBS_INDEX

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_PEBS_INDEX`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_PMC_COUNTERS

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_PMC_COUNTERS`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_PROCESS_START_KEY

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_PROCESS_START_KEY`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_RELATED_ACTIVITYID

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_RELATED_ACTIVITYID`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_STACK_TRACE32

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_STACK_TRACE32`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_STACK_TRACE64

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_STACK_TRACE64`



## winapi::um::evntcons::PEVENT_EXTENDED_ITEM_TS_ID

*Type Alias*: `*mut EVENT_EXTENDED_ITEM_TS_ID`



## winapi::um::evntcons::PEVENT_HEADER

*Type Alias*: `*mut EVENT_HEADER`



## winapi::um::evntcons::PEVENT_HEADER_EXTENDED_DATA_ITEM

*Type Alias*: `*mut EVENT_HEADER_EXTENDED_DATA_ITEM`



## winapi::um::evntcons::PEVENT_RECORD

*Type Alias*: `*mut EVENT_RECORD`



## winapi::um::evntcons::PROCESS_TRACE_MODE_EVENT_RECORD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::evntcons::PROCESS_TRACE_MODE_RAW_TIMESTAMP

*Constant*: `shared::minwindef::ULONG`



## winapi::um::evntcons::PROCESS_TRACE_MODE_REAL_TIME

*Constant*: `shared::minwindef::ULONG`



