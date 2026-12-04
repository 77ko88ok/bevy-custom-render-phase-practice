**winapi > shared > wmistr**

# Module: shared::wmistr

## Contents

**Structs**

- [`OFFSETINSTANCEDATAANDLENGTH`](#offsetinstancedataandlength)
- [`WMIREGGUIDW`](#wmiregguidw)
- [`WMIREGGUIDW_u`](#wmiregguidw_u)
- [`WMIREGINFOW`](#wmireginfow)
- [`WNODE_ALL_DATA`](#wnode_all_data)
- [`WNODE_ALL_DATA_u`](#wnode_all_data_u)
- [`WNODE_EVENT_ITEM`](#wnode_event_item)
- [`WNODE_EVENT_REFERENCE`](#wnode_event_reference)
- [`WNODE_EVENT_REFERENCE_u`](#wnode_event_reference_u)
- [`WNODE_HEADER`](#wnode_header)
- [`WNODE_HEADER_u1`](#wnode_header_u1)
- [`WNODE_HEADER_u1_s`](#wnode_header_u1_s)
- [`WNODE_HEADER_u2`](#wnode_header_u2)
- [`WNODE_METHOD_ITEM`](#wnode_method_item)
- [`WNODE_SINGLE_INSTANCE`](#wnode_single_instance)
- [`WNODE_SINGLE_ITEM`](#wnode_single_item)
- [`WNODE_TOO_SMALL`](#wnode_too_small)

**Constants**

- [`TRACELOG_ACCESS_KERNEL_LOGGER`](#tracelog_access_kernel_logger)
- [`TRACELOG_ACCESS_REALTIME`](#tracelog_access_realtime)
- [`TRACELOG_CREATE_INPROC`](#tracelog_create_inproc)
- [`TRACELOG_CREATE_ONDISK`](#tracelog_create_ondisk)
- [`TRACELOG_CREATE_REALTIME`](#tracelog_create_realtime)
- [`TRACELOG_GUID_ENABLE`](#tracelog_guid_enable)
- [`TRACELOG_JOIN_GROUP`](#tracelog_join_group)
- [`TRACELOG_LOG_EVENT`](#tracelog_log_event)
- [`TRACELOG_REGISTER_GUIDS`](#tracelog_register_guids)
- [`WMIGUID_ALL_ACCESS`](#wmiguid_all_access)
- [`WMIGUID_ALL_ACCESS_RS1`](#wmiguid_all_access_rs1)
- [`WMIGUID_ALL_ACCESS_WIN2K`](#wmiguid_all_access_win2k)
- [`WMIGUID_ALL_ACCESS_WINXP`](#wmiguid_all_access_winxp)
- [`WMIGUID_EXECUTE`](#wmiguid_execute)
- [`WMIGUID_NOTIFICATION`](#wmiguid_notification)
- [`WMIGUID_QUERY`](#wmiguid_query)
- [`WMIGUID_READ_DESCRIPTION`](#wmiguid_read_description)
- [`WMIGUID_SET`](#wmiguid_set)
- [`WMIREG_FLAG_EVENT_ONLY_GUID`](#wmireg_flag_event_only_guid)
- [`WMIREG_FLAG_EXPENSIVE`](#wmireg_flag_expensive)
- [`WMIREG_FLAG_INSTANCE_BASENAME`](#wmireg_flag_instance_basename)
- [`WMIREG_FLAG_INSTANCE_LIST`](#wmireg_flag_instance_list)
- [`WMIREG_FLAG_INSTANCE_PDO`](#wmireg_flag_instance_pdo)
- [`WMIREG_FLAG_REMOVE_GUID`](#wmireg_flag_remove_guid)
- [`WMIREG_FLAG_RESERVED1`](#wmireg_flag_reserved1)
- [`WMIREG_FLAG_RESERVED2`](#wmireg_flag_reserved2)
- [`WMIREG_FLAG_TRACED_GUID`](#wmireg_flag_traced_guid)
- [`WMIREG_FLAG_TRACE_CONTROL_GUID`](#wmireg_flag_trace_control_guid)
- [`WMI_CAPTURE_STATE`](#wmi_capture_state)
- [`WMI_DISABLE_COLLECTION`](#wmi_disable_collection)
- [`WMI_DISABLE_EVENTS`](#wmi_disable_events)
- [`WMI_ENABLE_COLLECTION`](#wmi_enable_collection)
- [`WMI_ENABLE_EVENTS`](#wmi_enable_events)
- [`WMI_EXECUTE_METHOD`](#wmi_execute_method)
- [`WMI_GET_ALL_DATA`](#wmi_get_all_data)
- [`WMI_GET_SINGLE_INSTANCE`](#wmi_get_single_instance)
- [`WMI_GLOBAL_LOGGER_ID`](#wmi_global_logger_id)
- [`WMI_GUIDTYPE_DATA`](#wmi_guidtype_data)
- [`WMI_GUIDTYPE_EVENT`](#wmi_guidtype_event)
- [`WMI_GUIDTYPE_TRACE`](#wmi_guidtype_trace)
- [`WMI_GUIDTYPE_TRACECONTROL`](#wmi_guidtype_tracecontrol)
- [`WMI_REGINFO`](#wmi_reginfo)
- [`WMI_SET_SINGLE_INSTANCE`](#wmi_set_single_instance)
- [`WMI_SET_SINGLE_ITEM`](#wmi_set_single_item)
- [`WNODE_FLAG_ALL_DATA`](#wnode_flag_all_data)
- [`WNODE_FLAG_ANSI_INSTANCENAMES`](#wnode_flag_ansi_instancenames)
- [`WNODE_FLAG_EVENT_ITEM`](#wnode_flag_event_item)
- [`WNODE_FLAG_EVENT_REFERENCE`](#wnode_flag_event_reference)
- [`WNODE_FLAG_FIXED_INSTANCE_SIZE`](#wnode_flag_fixed_instance_size)
- [`WNODE_FLAG_INSTANCES_SAME`](#wnode_flag_instances_same)
- [`WNODE_FLAG_INTERNAL`](#wnode_flag_internal)
- [`WNODE_FLAG_LOG_WNODE`](#wnode_flag_log_wnode)
- [`WNODE_FLAG_METHOD_ITEM`](#wnode_flag_method_item)
- [`WNODE_FLAG_NO_HEADER`](#wnode_flag_no_header)
- [`WNODE_FLAG_PDO_INSTANCE_NAMES`](#wnode_flag_pdo_instance_names)
- [`WNODE_FLAG_PERSIST_EVENT`](#wnode_flag_persist_event)
- [`WNODE_FLAG_SEND_DATA_BLOCK`](#wnode_flag_send_data_block)
- [`WNODE_FLAG_SEVERITY_MASK`](#wnode_flag_severity_mask)
- [`WNODE_FLAG_SINGLE_INSTANCE`](#wnode_flag_single_instance)
- [`WNODE_FLAG_SINGLE_ITEM`](#wnode_flag_single_item)
- [`WNODE_FLAG_STATIC_INSTANCE_NAMES`](#wnode_flag_static_instance_names)
- [`WNODE_FLAG_TOO_SMALL`](#wnode_flag_too_small)
- [`WNODE_FLAG_TRACED_GUID`](#wnode_flag_traced_guid)
- [`WNODE_FLAG_USE_GUID_PTR`](#wnode_flag_use_guid_ptr)
- [`WNODE_FLAG_USE_MOF_PTR`](#wnode_flag_use_mof_ptr)
- [`WNODE_FLAG_USE_TIMESTAMP`](#wnode_flag_use_timestamp)
- [`WNODE_FLAG_VERSIONED_PROPERTIES`](#wnode_flag_versioned_properties)

**Type Aliases**

- [`POFFSETINSTANCEDATAANDLENGTH`](#poffsetinstancedataandlength)
- [`PWMIREGGUIDW`](#pwmiregguidw)
- [`PWMIREGINFOW`](#pwmireginfow)
- [`PWNODE_ALL_DATA`](#pwnode_all_data)
- [`PWNODE_EVENT_ITEM`](#pwnode_event_item)
- [`PWNODE_EVENT_REFERENCE`](#pwnode_event_reference)
- [`PWNODE_HEADER`](#pwnode_header)
- [`PWNODE_METHOD_ITEM`](#pwnode_method_item)
- [`PWNODE_SINGLE_INSTANCE`](#pwnode_single_instance)
- [`PWNODE_SINGLE_ITEM`](#pwnode_single_item)
- [`PWNODE_TOO_SMALL`](#pwnode_too_small)
- [`WMIDPREQUESTCODE`](#wmidprequestcode)

---

## winapi::shared::wmistr::OFFSETINSTANCEDATAANDLENGTH

*Struct*

**Fields:**
- `OffsetInstanceData: shared::minwindef::ULONG`
- `LengthInstanceData: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OFFSETINSTANCEDATAANDLENGTH`



## winapi::shared::wmistr::POFFSETINSTANCEDATAANDLENGTH

*Type Alias*: `*mut OFFSETINSTANCEDATAANDLENGTH`



## winapi::shared::wmistr::PWMIREGGUIDW

*Type Alias*: `*mut WMIREGGUIDW`



## winapi::shared::wmistr::PWMIREGINFOW

*Type Alias*: `*mut WMIREGINFOW`



## winapi::shared::wmistr::PWNODE_ALL_DATA

*Type Alias*: `*mut WNODE_ALL_DATA`



## winapi::shared::wmistr::PWNODE_EVENT_ITEM

*Type Alias*: `*mut WNODE_EVENT_ITEM`



## winapi::shared::wmistr::PWNODE_EVENT_REFERENCE

*Type Alias*: `*mut WNODE_EVENT_REFERENCE`



## winapi::shared::wmistr::PWNODE_HEADER

*Type Alias*: `*mut WNODE_HEADER`



## winapi::shared::wmistr::PWNODE_METHOD_ITEM

*Type Alias*: `*mut WNODE_METHOD_ITEM`



## winapi::shared::wmistr::PWNODE_SINGLE_INSTANCE

*Type Alias*: `*mut WNODE_SINGLE_INSTANCE`



## winapi::shared::wmistr::PWNODE_SINGLE_ITEM

*Type Alias*: `*mut WNODE_SINGLE_ITEM`



## winapi::shared::wmistr::PWNODE_TOO_SMALL

*Type Alias*: `*mut WNODE_TOO_SMALL`



## winapi::shared::wmistr::TRACELOG_ACCESS_KERNEL_LOGGER

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::TRACELOG_ACCESS_REALTIME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::TRACELOG_CREATE_INPROC

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::TRACELOG_CREATE_ONDISK

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::TRACELOG_CREATE_REALTIME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::TRACELOG_GUID_ENABLE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::TRACELOG_JOIN_GROUP

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::TRACELOG_LOG_EVENT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::TRACELOG_REGISTER_GUIDS

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIDPREQUESTCODE

*Type Alias*: `u32`



## winapi::shared::wmistr::WMIGUID_ALL_ACCESS

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIGUID_ALL_ACCESS_RS1

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIGUID_ALL_ACCESS_WIN2K

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIGUID_ALL_ACCESS_WINXP

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIGUID_EXECUTE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIGUID_NOTIFICATION

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIGUID_QUERY

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIGUID_READ_DESCRIPTION

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIGUID_SET

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREGGUIDW

*Struct*

**Fields:**
- `Guid: shared::guiddef::GUID`
- `Flags: shared::minwindef::ULONG`
- `InstanceCount: shared::minwindef::ULONG`
- `u: WMIREGGUIDW_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WMIREGGUIDW`



## winapi::shared::wmistr::WMIREGGUIDW_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn InstanceNameList(self: &Self) -> &ULONG`
- `fn InstanceNameList_mut(self: & mut Self) -> & mut ULONG`
- `fn BaseNameOffset(self: &Self) -> &ULONG`
- `fn BaseNameOffset_mut(self: & mut Self) -> & mut ULONG`
- `fn Pdo(self: &Self) -> &ULONG_PTR`
- `fn Pdo_mut(self: & mut Self) -> & mut ULONG_PTR`
- `fn InstanceInfo(self: &Self) -> &ULONG_PTR`
- `fn InstanceInfo_mut(self: & mut Self) -> & mut ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WMIREGGUIDW_u`



## winapi::shared::wmistr::WMIREGINFOW

*Struct*

**Fields:**
- `BufferSize: shared::minwindef::ULONG`
- `NextWmiRegInfo: shared::minwindef::ULONG`
- `RegistryPath: shared::minwindef::ULONG`
- `MofResourceName: shared::minwindef::ULONG`
- `GuidGount: shared::minwindef::ULONG`
- `WmiRegGuid: [WMIREGGUIDW; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WMIREGINFOW`



## winapi::shared::wmistr::WMIREG_FLAG_EVENT_ONLY_GUID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_EXPENSIVE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_INSTANCE_BASENAME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_INSTANCE_LIST

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_INSTANCE_PDO

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_REMOVE_GUID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_RESERVED1

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_RESERVED2

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_TRACED_GUID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMIREG_FLAG_TRACE_CONTROL_GUID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMI_CAPTURE_STATE

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_DISABLE_COLLECTION

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_DISABLE_EVENTS

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_ENABLE_COLLECTION

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_ENABLE_EVENTS

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_EXECUTE_METHOD

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_GET_ALL_DATA

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_GET_SINGLE_INSTANCE

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_GLOBAL_LOGGER_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMI_GUIDTYPE_DATA

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMI_GUIDTYPE_EVENT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMI_GUIDTYPE_TRACE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMI_GUIDTYPE_TRACECONTROL

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WMI_REGINFO

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_SET_SINGLE_INSTANCE

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WMI_SET_SINGLE_ITEM

*Constant*: `WMIDPREQUESTCODE`



## winapi::shared::wmistr::WNODE_ALL_DATA

*Struct*

**Fields:**
- `WnodeHeader: WNODE_HEADER`
- `DataBlockOffset: shared::minwindef::ULONG`
- `InstanceCount: shared::minwindef::ULONG`
- `OffsetInstanceNameOffsets: shared::minwindef::ULONG`
- `u: WNODE_ALL_DATA_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_ALL_DATA`



## winapi::shared::wmistr::WNODE_ALL_DATA_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn FixedInstanceSize(self: &Self) -> &ULONG`
- `fn FixedInstanceSize_mut(self: & mut Self) -> & mut ULONG`
- `fn OffsetInstanceDataAndLength(self: &Self) -> &[OFFSETINSTANCEDATAANDLENGTH; 0]`
- `fn OffsetInstanceDataAndLength_mut(self: & mut Self) -> & mut [OFFSETINSTANCEDATAANDLENGTH; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_ALL_DATA_u`



## winapi::shared::wmistr::WNODE_EVENT_ITEM

*Struct*

**Fields:**
- `WnodeHeader: WNODE_HEADER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_EVENT_ITEM`



## winapi::shared::wmistr::WNODE_EVENT_REFERENCE

*Struct*

**Fields:**
- `WnodeHeader: WNODE_HEADER`
- `TargetGuid: shared::guiddef::GUID`
- `TargetDataBlockSize: shared::minwindef::ULONG`
- `u: WNODE_EVENT_REFERENCE_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_EVENT_REFERENCE`



## winapi::shared::wmistr::WNODE_EVENT_REFERENCE_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn TargetInstanceIndex(self: &Self) -> &ULONG`
- `fn TargetInstanceIndex_mut(self: & mut Self) -> & mut ULONG`
- `fn TargetInstanceName(self: &Self) -> &[WCHAR; 0]`
- `fn TargetInstanceName_mut(self: & mut Self) -> & mut [WCHAR; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_EVENT_REFERENCE_u`



## winapi::shared::wmistr::WNODE_FLAG_ALL_DATA

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_ANSI_INSTANCENAMES

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_EVENT_ITEM

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_EVENT_REFERENCE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_FIXED_INSTANCE_SIZE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_INSTANCES_SAME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_INTERNAL

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_LOG_WNODE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_METHOD_ITEM

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_NO_HEADER

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_PDO_INSTANCE_NAMES

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_PERSIST_EVENT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_SEND_DATA_BLOCK

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_SEVERITY_MASK

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_SINGLE_INSTANCE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_SINGLE_ITEM

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_STATIC_INSTANCE_NAMES

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_TOO_SMALL

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_TRACED_GUID

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_USE_GUID_PTR

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_USE_MOF_PTR

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_USE_TIMESTAMP

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_FLAG_VERSIONED_PROPERTIES

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::wmistr::WNODE_HEADER

*Struct*

**Fields:**
- `BufferSize: shared::minwindef::ULONG`
- `ProviderId: shared::minwindef::ULONG`
- `u1: WNODE_HEADER_u1`
- `u2: WNODE_HEADER_u2`
- `Guid: shared::guiddef::GUID`
- `ClientContext: shared::minwindef::ULONG`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_HEADER`



## winapi::shared::wmistr::WNODE_HEADER_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn HistoricalContext(self: &Self) -> &ULONG64`
- `fn HistoricalContext_mut(self: & mut Self) -> & mut ULONG64`
- `fn s(self: &Self) -> &WNODE_HEADER_u1_s`
- `fn s_mut(self: & mut Self) -> & mut WNODE_HEADER_u1_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_HEADER_u1`



## winapi::shared::wmistr::WNODE_HEADER_u1_s

*Struct*

**Fields:**
- `Version: shared::minwindef::ULONG`
- `Linkage: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_HEADER_u1_s`



## winapi::shared::wmistr::WNODE_HEADER_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn CountLost(self: &Self) -> &ULONG`
- `fn CountLost_mut(self: & mut Self) -> & mut ULONG`
- `fn KernelHandle(self: &Self) -> &HANDLE`
- `fn KernelHandle_mut(self: & mut Self) -> & mut HANDLE`
- `fn TimeStamp(self: &Self) -> &LARGE_INTEGER`
- `fn TimeStamp_mut(self: & mut Self) -> & mut LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_HEADER_u2`



## winapi::shared::wmistr::WNODE_METHOD_ITEM

*Struct*

**Fields:**
- `WnodeHeader: WNODE_HEADER`
- `OffsetInstanceName: shared::minwindef::ULONG`
- `InstanceIndex: shared::minwindef::ULONG`
- `MethodId: shared::minwindef::ULONG`
- `DataBlockOffset: shared::minwindef::ULONG`
- `SizeDataBlock: shared::minwindef::ULONG`
- `VariableData: [shared::minwindef::UCHAR; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_METHOD_ITEM`



## winapi::shared::wmistr::WNODE_SINGLE_INSTANCE

*Struct*

**Fields:**
- `WnodeHeader: WNODE_HEADER`
- `OffsetInstanceName: shared::minwindef::ULONG`
- `InstanceIndex: shared::minwindef::ULONG`
- `DataBlockOffset: shared::minwindef::ULONG`
- `SizeDataBlock: shared::minwindef::ULONG`
- `VariableData: [shared::minwindef::UCHAR; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_SINGLE_INSTANCE`



## winapi::shared::wmistr::WNODE_SINGLE_ITEM

*Struct*

**Fields:**
- `WnodeHeader: WNODE_HEADER`
- `OffsetInstanceName: shared::minwindef::ULONG`
- `InstanceIndex: shared::minwindef::ULONG`
- `ItemId: shared::minwindef::ULONG`
- `DataBlockOffset: shared::minwindef::ULONG`
- `SizeDataItem: shared::minwindef::ULONG`
- `VariableData: [shared::minwindef::UCHAR; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_SINGLE_ITEM`



## winapi::shared::wmistr::WNODE_TOO_SMALL

*Struct*

**Fields:**
- `WnodeHeader: WNODE_HEADER`
- `SizeNeeded: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNODE_TOO_SMALL`



