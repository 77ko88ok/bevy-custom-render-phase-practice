**ntapi > ntlpcapi**

# Module: ntlpcapi

## Contents

**Structs**

- [`ALPC_BASIC_INFORMATION`](#alpc_basic_information)
- [`ALPC_COMPLETION_LIST_HEADER`](#alpc_completion_list_header)
- [`ALPC_COMPLETION_LIST_STATE`](#alpc_completion_list_state)
- [`ALPC_CONTEXT_ATTR`](#alpc_context_attr)
- [`ALPC_DATA_VIEW_ATTR`](#alpc_data_view_attr)
- [`ALPC_HANDLE_ATTR`](#alpc_handle_attr)
- [`ALPC_HANDLE_ATTR32`](#alpc_handle_attr32)
- [`ALPC_MESSAGE_ATTRIBUTES`](#alpc_message_attributes)
- [`ALPC_MESSAGE_HANDLE_INFORMATION`](#alpc_message_handle_information)
- [`ALPC_PORT_ASSOCIATE_COMPLETION_PORT`](#alpc_port_associate_completion_port)
- [`ALPC_PORT_ATTRIBUTES`](#alpc_port_attributes)
- [`ALPC_PORT_COMPLETION_LIST_INFORMATION`](#alpc_port_completion_list_information)
- [`ALPC_PORT_MESSAGE_ZONE_INFORMATION`](#alpc_port_message_zone_information)
- [`ALPC_SECURITY_ATTR`](#alpc_security_attr)
- [`ALPC_SERVER_INFORMATION_Out`](#alpc_server_information_out)
- [`LPC_CLIENT_DIED_MSG`](#lpc_client_died_msg)
- [`LPC_CLIENT_DIED_MSG64`](#lpc_client_died_msg64)
- [`PORT_DATA_ENTRY`](#port_data_entry)
- [`PORT_DATA_INFORMATION`](#port_data_information)
- [`PORT_MESSAGE`](#port_message)
- [`PORT_MESSAGE64`](#port_message64)
- [`PORT_MESSAGE64_u1_s`](#port_message64_u1_s)
- [`PORT_MESSAGE64_u2_s`](#port_message64_u2_s)
- [`PORT_MESSAGE_u1_s`](#port_message_u1_s)
- [`PORT_MESSAGE_u2_s`](#port_message_u2_s)
- [`PORT_VIEW`](#port_view)
- [`PORT_VIEW64`](#port_view64)
- [`REMOTE_PORT_VIEW`](#remote_port_view)
- [`REMOTE_PORT_VIEW64`](#remote_port_view64)

**Unions**

- [`ALPC_SERVER_INFORMATION`](#alpc_server_information)
- [`PORT_MESSAGE64_u1`](#port_message64_u1)
- [`PORT_MESSAGE64_u2`](#port_message64_u2)
- [`PORT_MESSAGE64_u3`](#port_message64_u3)
- [`PORT_MESSAGE64_u4`](#port_message64_u4)
- [`PORT_MESSAGE_u1`](#port_message_u1)
- [`PORT_MESSAGE_u2`](#port_message_u2)
- [`PORT_MESSAGE_u3`](#port_message_u3)
- [`PORT_MESSAGE_u4`](#port_message_u4)

**Functions**

- [`AlpcAdjustCompletionListConcurrencyCount`](#alpcadjustcompletionlistconcurrencycount)
- [`AlpcFreeCompletionListMessage`](#alpcfreecompletionlistmessage)
- [`AlpcGetCompletionListLastMessageInformation`](#alpcgetcompletionlistlastmessageinformation)
- [`AlpcGetCompletionListMessageAttributes`](#alpcgetcompletionlistmessageattributes)
- [`AlpcGetHeaderSize`](#alpcgetheadersize)
- [`AlpcGetMessageAttribute`](#alpcgetmessageattribute)
- [`AlpcGetMessageFromCompletionList`](#alpcgetmessagefromcompletionlist)
- [`AlpcGetOutstandingCompletionListMessageCount`](#alpcgetoutstandingcompletionlistmessagecount)
- [`AlpcInitializeMessageAttribute`](#alpcinitializemessageattribute)
- [`AlpcMaxAllowedMessageLength`](#alpcmaxallowedmessagelength)
- [`AlpcRegisterCompletionList`](#alpcregistercompletionlist)
- [`AlpcRegisterCompletionListWorkerThread`](#alpcregistercompletionlistworkerthread)
- [`AlpcRundownCompletionList`](#alpcrundowncompletionlist)
- [`AlpcUnregisterCompletionList`](#alpcunregistercompletionlist)
- [`AlpcUnregisterCompletionListWorkerThread`](#alpcunregistercompletionlistworkerthread)
- [`NtAcceptConnectPort`](#ntacceptconnectport)
- [`NtAlpcAcceptConnectPort`](#ntalpcacceptconnectport)
- [`NtAlpcCancelMessage`](#ntalpccancelmessage)
- [`NtAlpcConnectPort`](#ntalpcconnectport)
- [`NtAlpcConnectPortEx`](#ntalpcconnectportex)
- [`NtAlpcCreatePort`](#ntalpccreateport)
- [`NtAlpcCreatePortSection`](#ntalpccreateportsection)
- [`NtAlpcCreateResourceReserve`](#ntalpccreateresourcereserve)
- [`NtAlpcCreateSectionView`](#ntalpccreatesectionview)
- [`NtAlpcCreateSecurityContext`](#ntalpccreatesecuritycontext)
- [`NtAlpcDeletePortSection`](#ntalpcdeleteportsection)
- [`NtAlpcDeleteResourceReserve`](#ntalpcdeleteresourcereserve)
- [`NtAlpcDeleteSectionView`](#ntalpcdeletesectionview)
- [`NtAlpcDeleteSecurityContext`](#ntalpcdeletesecuritycontext)
- [`NtAlpcDisconnectPort`](#ntalpcdisconnectport)
- [`NtAlpcImpersonateClientContainerOfPort`](#ntalpcimpersonateclientcontainerofport)
- [`NtAlpcImpersonateClientOfPort`](#ntalpcimpersonateclientofport)
- [`NtAlpcOpenSenderProcess`](#ntalpcopensenderprocess)
- [`NtAlpcOpenSenderThread`](#ntalpcopensenderthread)
- [`NtAlpcQueryInformation`](#ntalpcqueryinformation)
- [`NtAlpcQueryInformationMessage`](#ntalpcqueryinformationmessage)
- [`NtAlpcRevokeSecurityContext`](#ntalpcrevokesecuritycontext)
- [`NtAlpcSendWaitReceivePort`](#ntalpcsendwaitreceiveport)
- [`NtAlpcSetInformation`](#ntalpcsetinformation)
- [`NtCompleteConnectPort`](#ntcompleteconnectport)
- [`NtConnectPort`](#ntconnectport)
- [`NtCreatePort`](#ntcreateport)
- [`NtCreateWaitablePort`](#ntcreatewaitableport)
- [`NtImpersonateClientOfPort`](#ntimpersonateclientofport)
- [`NtListenPort`](#ntlistenport)
- [`NtQueryInformationPort`](#ntqueryinformationport)
- [`NtReadRequestData`](#ntreadrequestdata)
- [`NtReplyPort`](#ntreplyport)
- [`NtReplyWaitReceivePort`](#ntreplywaitreceiveport)
- [`NtReplyWaitReceivePortEx`](#ntreplywaitreceiveportex)
- [`NtReplyWaitReplyPort`](#ntreplywaitreplyport)
- [`NtRequestPort`](#ntrequestport)
- [`NtRequestWaitReplyPort`](#ntrequestwaitreplyport)
- [`NtSecureConnectPort`](#ntsecureconnectport)
- [`NtWriteRequestData`](#ntwriterequestdata)

**Constants**

- [`ALPC_CANCELFLGP_FLUSH`](#alpc_cancelflgp_flush)
- [`ALPC_CANCELFLG_NO_CONTEXT_CHECK`](#alpc_cancelflg_no_context_check)
- [`ALPC_CANCELFLG_TRY_CANCEL`](#alpc_cancelflg_try_cancel)
- [`ALPC_COMPLETION_LIST_BUFFER_GRANULARITY_MASK`](#alpc_completion_list_buffer_granularity_mask)
- [`ALPC_HANDLEFLG_DUPLICATE_INHERIT`](#alpc_handleflg_duplicate_inherit)
- [`ALPC_HANDLEFLG_DUPLICATE_SAME_ACCESS`](#alpc_handleflg_duplicate_same_access)
- [`ALPC_HANDLEFLG_DUPLICATE_SAME_ATTRIBUTES`](#alpc_handleflg_duplicate_same_attributes)
- [`ALPC_MESSAGE_CONTEXT_ATTRIBUTE`](#alpc_message_context_attribute)
- [`ALPC_MESSAGE_HANDLE_ATTRIBUTE`](#alpc_message_handle_attribute)
- [`ALPC_MESSAGE_SECURITY_ATTRIBUTE`](#alpc_message_security_attribute)
- [`ALPC_MESSAGE_VIEW_ATTRIBUTE`](#alpc_message_view_attribute)
- [`ALPC_MSGFLG_LPC_MODE`](#alpc_msgflg_lpc_mode)
- [`ALPC_MSGFLG_RELEASE_MESSAGE`](#alpc_msgflg_release_message)
- [`ALPC_MSGFLG_REPLY_MESSAGE`](#alpc_msgflg_reply_message)
- [`ALPC_MSGFLG_SYNC_REQUEST`](#alpc_msgflg_sync_request)
- [`ALPC_MSGFLG_WAIT_ALERTABLE`](#alpc_msgflg_wait_alertable)
- [`ALPC_MSGFLG_WAIT_USER_MODE`](#alpc_msgflg_wait_user_mode)
- [`ALPC_MSGFLG_WOW64_CALL`](#alpc_msgflg_wow64_call)
- [`ALPC_PORFLG_ALLOW_LPC_REQUESTS`](#alpc_porflg_allow_lpc_requests)
- [`ALPC_PORFLG_SYSTEM_PROCESS`](#alpc_porflg_system_process)
- [`ALPC_PORFLG_WAITABLE_PORT`](#alpc_porflg_waitable_port)
- [`ALPC_SECFLG_CREATE_HANDLE`](#alpc_secflg_create_handle)
- [`ALPC_VIEWFLG_NOT_SECURE`](#alpc_viewflg_not_secure)
- [`AlpcAdjustCompletionListConcurrencyCountInformation`](#alpcadjustcompletionlistconcurrencycountinformation)
- [`AlpcAssociateCompletionPortInformation`](#alpcassociatecompletionportinformation)
- [`AlpcBasicInformation`](#alpcbasicinformation)
- [`AlpcCompletionListRundownInformation`](#alpccompletionlistrundowninformation)
- [`AlpcConnectedSIDInformation`](#alpcconnectedsidinformation)
- [`AlpcMessageDirectStatusInformation`](#alpcmessagedirectstatusinformation)
- [`AlpcMessageHandleInformation`](#alpcmessagehandleinformation)
- [`AlpcMessageSidInformation`](#alpcmessagesidinformation)
- [`AlpcMessageTokenModifiedIdInformation`](#alpcmessagetokenmodifiedidinformation)
- [`AlpcMessageZoneInformation`](#alpcmessagezoneinformation)
- [`AlpcPortInformation`](#alpcportinformation)
- [`AlpcRegisterCallbackInformation`](#alpcregistercallbackinformation)
- [`AlpcRegisterCompletionListInformation`](#alpcregistercompletionlistinformation)
- [`AlpcServerInformation`](#alpcserverinformation)
- [`AlpcUnregisterCompletionListInformation`](#alpcunregistercompletionlistinformation)
- [`AlpcWaitForPortReferences`](#alpcwaitforportreferences)
- [`LPC_CLIENT_DIED`](#lpc_client_died)
- [`LPC_CONNECTION_REQUEST`](#lpc_connection_request)
- [`LPC_DATAGRAM`](#lpc_datagram)
- [`LPC_DEBUG_EVENT`](#lpc_debug_event)
- [`LPC_ERROR_EVENT`](#lpc_error_event)
- [`LPC_EXCEPTION`](#lpc_exception)
- [`LPC_KERNELMODE_MESSAGE`](#lpc_kernelmode_message)
- [`LPC_LOST_REPLY`](#lpc_lost_reply)
- [`LPC_MAX_CONNECTION_INFO_SIZE`](#lpc_max_connection_info_size)
- [`LPC_NO_IMPERSONATE`](#lpc_no_impersonate)
- [`LPC_PORT_CLOSED`](#lpc_port_closed)
- [`LPC_REPLY`](#lpc_reply)
- [`LPC_REQUEST`](#lpc_request)
- [`MaxAlpcMessageInfoClass`](#maxalpcmessageinfoclass)
- [`PORT_ALL_ACCESS`](#port_all_access)
- [`PORT_CONNECT`](#port_connect)
- [`PORT_MAXIMUM_MESSAGE_LENGTH`](#port_maximum_message_length)
- [`PORT_TOTAL_MAXIMUM_MESSAGE_LENGTH`](#port_total_maximum_message_length)
- [`PORT_VALID_OBJECT_ATTRIBUTES`](#port_valid_object_attributes)
- [`PortBasicInformation`](#portbasicinformation)
- [`PortDumpInformation`](#portdumpinformation)

**Type Aliases**

- [`ALPC_HANDLE`](#alpc_handle)
- [`ALPC_MESSAGE_INFORMATION_CLASS`](#alpc_message_information_class)
- [`ALPC_PORT_INFORMATION_CLASS`](#alpc_port_information_class)
- [`PALPC_BASIC_INFORMATION`](#palpc_basic_information)
- [`PALPC_COMPLETION_LIST_HEADER`](#palpc_completion_list_header)
- [`PALPC_COMPLETION_LIST_STATE`](#palpc_completion_list_state)
- [`PALPC_CONTEXT_ATTR`](#palpc_context_attr)
- [`PALPC_DATA_VIEW_ATTR`](#palpc_data_view_attr)
- [`PALPC_HANDLE`](#palpc_handle)
- [`PALPC_HANDLE_ATTR`](#palpc_handle_attr)
- [`PALPC_HANDLE_ATTR32`](#palpc_handle_attr32)
- [`PALPC_MESSAGE_ATTRIBUTES`](#palpc_message_attributes)
- [`PALPC_MESSAGE_HANDLE_INFORMATION`](#palpc_message_handle_information)
- [`PALPC_MESSAGE_INFORMATION_CLASS`](#palpc_message_information_class)
- [`PALPC_PORT_ASSOCIATE_COMPLETION_PORT`](#palpc_port_associate_completion_port)
- [`PALPC_PORT_ATTRIBUTES`](#palpc_port_attributes)
- [`PALPC_PORT_COMPLETION_LIST_INFORMATION`](#palpc_port_completion_list_information)
- [`PALPC_PORT_MESSAGE_ZONE_INFORMATION`](#palpc_port_message_zone_information)
- [`PALPC_SECURITY_ATTR`](#palpc_security_attr)
- [`PALPC_SERVER_INFORMATION`](#palpc_server_information)
- [`PLPC_CLIENT_DIED_MSG`](#plpc_client_died_msg)
- [`PLPC_CLIENT_DIED_MSG64`](#plpc_client_died_msg64)
- [`PORT_INFORMATION_CLASS`](#port_information_class)
- [`PPORT_DATA_ENTRY`](#pport_data_entry)
- [`PPORT_DATA_INFORMATION`](#pport_data_information)
- [`PPORT_MESSAGE`](#pport_message)
- [`PPORT_MESSAGE64`](#pport_message64)
- [`PPORT_VIEW`](#pport_view)
- [`PPORT_VIEW64`](#pport_view64)
- [`PREMOTE_PORT_VIEW`](#premote_port_view)
- [`PREMOTE_PORT_VIEW64`](#premote_port_view64)

---

## ntapi::ntlpcapi::ALPC_BASIC_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `SequenceNo: winapi::shared::ntdef::ULONG`
- `PortContext: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_BASIC_INFORMATION`



## ntapi::ntlpcapi::ALPC_CANCELFLGP_FLUSH

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_CANCELFLG_NO_CONTEXT_CHECK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_CANCELFLG_TRY_CANCEL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_COMPLETION_LIST_BUFFER_GRANULARITY_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_COMPLETION_LIST_HEADER

*Struct*

**Fields:**
- `StartMagic: winapi::shared::basetsd::ULONG64`
- `TotalSize: winapi::shared::ntdef::ULONG`
- `ListOffset: winapi::shared::ntdef::ULONG`
- `ListSize: winapi::shared::ntdef::ULONG`
- `BitmapOffset: winapi::shared::ntdef::ULONG`
- `BitmapSize: winapi::shared::ntdef::ULONG`
- `DataOffset: winapi::shared::ntdef::ULONG`
- `DataSize: winapi::shared::ntdef::ULONG`
- `AttributeFlags: winapi::shared::ntdef::ULONG`
- `AttributeSize: winapi::shared::ntdef::ULONG`
- `__padding0: [u64; 10]`
- `State: ALPC_COMPLETION_LIST_STATE`
- `LastMessageId: winapi::shared::ntdef::ULONG`
- `LastCallbackId: winapi::shared::ntdef::ULONG`
- `__padding1: [u32; 28]`
- `PostCount: winapi::shared::ntdef::ULONG`
- `__padding2: [u32; 31]`
- `ReturnCount: winapi::shared::ntdef::ULONG`
- `__padding3: [u32; 31]`
- `LogSequenceNumber: winapi::shared::ntdef::ULONG`
- `__padding4: [u64; 15]`
- `UserLock: winapi::um::winnt::RTL_SRWLOCK`
- `EndMagic: winapi::shared::basetsd::ULONG64`
- `__padding5: [u64; 14]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_COMPLETION_LIST_HEADER`



## ntapi::ntlpcapi::ALPC_COMPLETION_LIST_STATE

*Struct*

**Fields:**
- `Value: winapi::shared::basetsd::ULONG64`

**Methods:**

- `fn Head(self: &Self) -> ULONG64`
- `fn set_Head(self: & mut Self, val: ULONG64)`
- `fn Tail(self: &Self) -> ULONG64`
- `fn set_Tail(self: & mut Self, val: ULONG64)`
- `fn ActiveThreadCount(self: &Self) -> ULONG64`
- `fn set_ActiveThreadCount(self: & mut Self, val: ULONG64)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_COMPLETION_LIST_STATE`



## ntapi::ntlpcapi::ALPC_CONTEXT_ATTR

*Struct*

**Fields:**
- `PortContext: winapi::shared::ntdef::PVOID`
- `MessageContext: winapi::shared::ntdef::PVOID`
- `Sequence: winapi::shared::ntdef::ULONG`
- `MessageId: winapi::shared::ntdef::ULONG`
- `CallbackId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_CONTEXT_ATTR`



## ntapi::ntlpcapi::ALPC_DATA_VIEW_ATTR

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `SectionHandle: ALPC_HANDLE`
- `ViewBase: winapi::shared::ntdef::PVOID`
- `ViewSize: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_DATA_VIEW_ATTR`



## ntapi::ntlpcapi::ALPC_HANDLE

*Type Alias*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntlpcapi::ALPC_HANDLEFLG_DUPLICATE_INHERIT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_HANDLEFLG_DUPLICATE_SAME_ACCESS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_HANDLEFLG_DUPLICATE_SAME_ATTRIBUTES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_HANDLE_ATTR

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `Reserved0: winapi::shared::ntdef::ULONG`
- `SameAccess: winapi::shared::ntdef::ULONG`
- `SameAttributes: winapi::shared::ntdef::ULONG`
- `Indirect: winapi::shared::ntdef::ULONG`
- `Inherit: winapi::shared::ntdef::ULONG`
- `Reserved1: winapi::shared::ntdef::ULONG`
- `Handle: winapi::shared::ntdef::HANDLE`
- `HandleAttrArray: PALPC_HANDLE_ATTR32`
- `ObjectType: winapi::shared::ntdef::ULONG`
- `HandleCount: winapi::shared::ntdef::ULONG`
- `DesiredAccess: winapi::um::winnt::ACCESS_MASK`
- `GrantedAccess: winapi::um::winnt::ACCESS_MASK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_HANDLE_ATTR`



## ntapi::ntlpcapi::ALPC_HANDLE_ATTR32

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `Reserved0: winapi::shared::ntdef::ULONG`
- `SameAccess: winapi::shared::ntdef::ULONG`
- `SameAttributes: winapi::shared::ntdef::ULONG`
- `Indirect: winapi::shared::ntdef::ULONG`
- `Inherit: winapi::shared::ntdef::ULONG`
- `Reserved1: winapi::shared::ntdef::ULONG`
- `Handle: winapi::shared::ntdef::ULONG`
- `ObjectType: winapi::shared::ntdef::ULONG`
- `DesiredAccess: winapi::shared::ntdef::ULONG`
- `GrantedAccess: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_HANDLE_ATTR32`



## ntapi::ntlpcapi::ALPC_MESSAGE_ATTRIBUTES

*Struct*

**Fields:**
- `AllocatedAttributes: winapi::shared::ntdef::ULONG`
- `ValidAttributes: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_MESSAGE_ATTRIBUTES`



## ntapi::ntlpcapi::ALPC_MESSAGE_CONTEXT_ATTRIBUTE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MESSAGE_HANDLE_ATTRIBUTE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MESSAGE_HANDLE_INFORMATION

*Struct*

**Fields:**
- `Index: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `Handle: winapi::shared::ntdef::ULONG`
- `ObjectType: winapi::shared::ntdef::ULONG`
- `GrantedAccess: winapi::um::winnt::ACCESS_MASK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_MESSAGE_HANDLE_INFORMATION`



## ntapi::ntlpcapi::ALPC_MESSAGE_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntlpcapi::ALPC_MESSAGE_SECURITY_ATTRIBUTE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MESSAGE_VIEW_ATTRIBUTE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MSGFLG_LPC_MODE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MSGFLG_RELEASE_MESSAGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MSGFLG_REPLY_MESSAGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MSGFLG_SYNC_REQUEST

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MSGFLG_WAIT_ALERTABLE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MSGFLG_WAIT_USER_MODE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_MSGFLG_WOW64_CALL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_PORFLG_ALLOW_LPC_REQUESTS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_PORFLG_SYSTEM_PROCESS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_PORFLG_WAITABLE_PORT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_PORT_ASSOCIATE_COMPLETION_PORT

*Struct*

**Fields:**
- `CompletionKey: winapi::shared::ntdef::PVOID`
- `CompletionPort: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_PORT_ASSOCIATE_COMPLETION_PORT`



## ntapi::ntlpcapi::ALPC_PORT_ATTRIBUTES

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `SecurityQos: winapi::um::winnt::SECURITY_QUALITY_OF_SERVICE`
- `MaxMessageLength: winapi::shared::basetsd::SIZE_T`
- `MemoryBandwidth: winapi::shared::basetsd::SIZE_T`
- `MaxPoolUsage: winapi::shared::basetsd::SIZE_T`
- `MaxSectionSize: winapi::shared::basetsd::SIZE_T`
- `MaxViewSize: winapi::shared::basetsd::SIZE_T`
- `MaxTotalSectionSize: winapi::shared::basetsd::SIZE_T`
- `DupObjectTypes: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_PORT_ATTRIBUTES`



## ntapi::ntlpcapi::ALPC_PORT_COMPLETION_LIST_INFORMATION

*Struct*

**Fields:**
- `Buffer: winapi::shared::ntdef::PVOID`
- `Size: winapi::shared::ntdef::ULONG`
- `ConcurrencyCount: winapi::shared::ntdef::ULONG`
- `AttributeFlags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_PORT_COMPLETION_LIST_INFORMATION`



## ntapi::ntlpcapi::ALPC_PORT_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntlpcapi::ALPC_PORT_MESSAGE_ZONE_INFORMATION

*Struct*

**Fields:**
- `Buffer: winapi::shared::ntdef::PVOID`
- `Size: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_PORT_MESSAGE_ZONE_INFORMATION`



## ntapi::ntlpcapi::ALPC_SECFLG_CREATE_HANDLE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::ALPC_SECURITY_ATTR

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `QoS: winapi::um::winnt::PSECURITY_QUALITY_OF_SERVICE`
- `ContextHandle: ALPC_HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_SECURITY_ATTR`



## ntapi::ntlpcapi::ALPC_SERVER_INFORMATION

*Union*

**Fields:**
- `ThreadHandle: winapi::shared::ntdef::HANDLE`
- `Out: ALPC_SERVER_INFORMATION_Out`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_SERVER_INFORMATION`



## ntapi::ntlpcapi::ALPC_SERVER_INFORMATION_Out

*Struct*

**Fields:**
- `ThreadBlocked: winapi::shared::ntdef::BOOLEAN`
- `ConnectedProcessId: winapi::shared::ntdef::HANDLE`
- `ConnectionPortName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALPC_SERVER_INFORMATION_Out`



## ntapi::ntlpcapi::ALPC_VIEWFLG_NOT_SECURE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::AlpcAdjustCompletionListConcurrencyCount

*Function*

```rust
fn AlpcAdjustCompletionListConcurrencyCount(PortHandle: HANDLE, ConcurrencyCount: ULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::AlpcAdjustCompletionListConcurrencyCountInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcAssociateCompletionPortInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcBasicInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcCompletionListRundownInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcConnectedSIDInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcFreeCompletionListMessage

*Function*

```rust
fn AlpcFreeCompletionListMessage(CompletionList: PVOID, Message: PPORT_MESSAGE)
```



## ntapi::ntlpcapi::AlpcGetCompletionListLastMessageInformation

*Function*

```rust
fn AlpcGetCompletionListLastMessageInformation(CompletionList: PVOID, LastMessageId: PULONG, LastCallbackId: PULONG)
```



## ntapi::ntlpcapi::AlpcGetCompletionListMessageAttributes

*Function*

```rust
fn AlpcGetCompletionListMessageAttributes(CompletionList: PVOID, Message: PPORT_MESSAGE) -> PALPC_MESSAGE_ATTRIBUTES
```



## ntapi::ntlpcapi::AlpcGetHeaderSize

*Function*

```rust
fn AlpcGetHeaderSize(Flags: ULONG) -> ULONG
```



## ntapi::ntlpcapi::AlpcGetMessageAttribute

*Function*

```rust
fn AlpcGetMessageAttribute(Buffer: PALPC_MESSAGE_ATTRIBUTES, AttributeFlag: ULONG) -> PVOID
```



## ntapi::ntlpcapi::AlpcGetMessageFromCompletionList

*Function*

```rust
fn AlpcGetMessageFromCompletionList(CompletionList: PVOID, MessageAttributes: *mut PALPC_MESSAGE_ATTRIBUTES) -> PPORT_MESSAGE
```



## ntapi::ntlpcapi::AlpcGetOutstandingCompletionListMessageCount

*Function*

```rust
fn AlpcGetOutstandingCompletionListMessageCount(CompletionList: PVOID) -> ULONG
```



## ntapi::ntlpcapi::AlpcInitializeMessageAttribute

*Function*

```rust
fn AlpcInitializeMessageAttribute(AttributeFlags: ULONG, Buffer: PALPC_MESSAGE_ATTRIBUTES, BufferSize: ULONG, RequiredBufferSize: PULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::AlpcMaxAllowedMessageLength

*Function*

```rust
fn AlpcMaxAllowedMessageLength() -> ULONG
```



## ntapi::ntlpcapi::AlpcMessageDirectStatusInformation

*Constant*: `ALPC_MESSAGE_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcMessageHandleInformation

*Constant*: `ALPC_MESSAGE_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcMessageSidInformation

*Constant*: `ALPC_MESSAGE_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcMessageTokenModifiedIdInformation

*Constant*: `ALPC_MESSAGE_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcMessageZoneInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcPortInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcRegisterCallbackInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcRegisterCompletionList

*Function*

```rust
fn AlpcRegisterCompletionList(PortHandle: HANDLE, Buffer: PALPC_COMPLETION_LIST_HEADER, Size: ULONG, ConcurrencyCount: ULONG, AttributeFlags: ULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::AlpcRegisterCompletionListInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcRegisterCompletionListWorkerThread

*Function*

```rust
fn AlpcRegisterCompletionListWorkerThread(CompletionList: PVOID) -> BOOLEAN
```



## ntapi::ntlpcapi::AlpcRundownCompletionList

*Function*

```rust
fn AlpcRundownCompletionList(PortHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntlpcapi::AlpcServerInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcUnregisterCompletionList

*Function*

```rust
fn AlpcUnregisterCompletionList(PortHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntlpcapi::AlpcUnregisterCompletionListInformation

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::AlpcUnregisterCompletionListWorkerThread

*Function*

```rust
fn AlpcUnregisterCompletionListWorkerThread(CompletionList: PVOID) -> BOOLEAN
```



## ntapi::ntlpcapi::AlpcWaitForPortReferences

*Constant*: `ALPC_PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::LPC_CLIENT_DIED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_CLIENT_DIED_MSG

*Struct*

**Fields:**
- `PortMsg: PORT_MESSAGE`
- `CreateTime: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LPC_CLIENT_DIED_MSG`



## ntapi::ntlpcapi::LPC_CLIENT_DIED_MSG64

*Struct*

**Fields:**
- `PortMsg: PORT_MESSAGE64`
- `CreateTime: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LPC_CLIENT_DIED_MSG64`



## ntapi::ntlpcapi::LPC_CONNECTION_REQUEST

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_DATAGRAM

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_DEBUG_EVENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_ERROR_EVENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_EXCEPTION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_KERNELMODE_MESSAGE

*Constant*: `winapi::shared::ntdef::CSHORT`



## ntapi::ntlpcapi::LPC_LOST_REPLY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_MAX_CONNECTION_INFO_SIZE

*Constant*: `u32`



## ntapi::ntlpcapi::LPC_NO_IMPERSONATE

*Constant*: `winapi::shared::ntdef::CSHORT`



## ntapi::ntlpcapi::LPC_PORT_CLOSED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_REPLY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::LPC_REQUEST

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntlpcapi::MaxAlpcMessageInfoClass

*Constant*: `ALPC_MESSAGE_INFORMATION_CLASS`



## ntapi::ntlpcapi::NtAcceptConnectPort

*Function*

```rust
fn NtAcceptConnectPort(PortHandle: PHANDLE, PortContext: PVOID, ConnectionRequest: PPORT_MESSAGE, AcceptConnection: BOOLEAN, ServerView: PPORT_VIEW, ClientView: PREMOTE_PORT_VIEW) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcAcceptConnectPort

*Function*

```rust
fn NtAlpcAcceptConnectPort(PortHandle: PHANDLE, ConnectionPortHandle: HANDLE, Flags: ULONG, ObjectAttributes: POBJECT_ATTRIBUTES, PortAttributes: PALPC_PORT_ATTRIBUTES, PortContext: PVOID, ConnectionRequest: PPORT_MESSAGE, ConnectionMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, AcceptConnection: BOOLEAN) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcCancelMessage

*Function*

```rust
fn NtAlpcCancelMessage(PortHandle: HANDLE, Flags: ULONG, MessageContext: PALPC_CONTEXT_ATTR) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcConnectPort

*Function*

```rust
fn NtAlpcConnectPort(PortHandle: PHANDLE, PortName: PUNICODE_STRING, ObjectAttributes: POBJECT_ATTRIBUTES, PortAttributes: PALPC_PORT_ATTRIBUTES, Flags: ULONG, RequiredServerSid: PSID, ConnectionMessage: PPORT_MESSAGE, BufferLength: PULONG, OutMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, InMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcConnectPortEx

*Function*

```rust
fn NtAlpcConnectPortEx(PortHandle: PHANDLE, ConnectionPortObjectAttributes: POBJECT_ATTRIBUTES, ClientPortObjectAttributes: POBJECT_ATTRIBUTES, PortAttributes: PALPC_PORT_ATTRIBUTES, Flags: ULONG, ServerSecurityRequirements: PSECURITY_DESCRIPTOR, ConnectionMessage: PPORT_MESSAGE, BufferLength: PSIZE_T, OutMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, InMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcCreatePort

*Function*

```rust
fn NtAlpcCreatePort(PortHandle: PHANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, PortAttributes: PALPC_PORT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcCreatePortSection

*Function*

```rust
fn NtAlpcCreatePortSection(PortHandle: HANDLE, Flags: ULONG, SectionHandle: HANDLE, SectionSize: SIZE_T, AlpcSectionHandle: PALPC_HANDLE, ActualSectionSize: PSIZE_T) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcCreateResourceReserve

*Function*

```rust
fn NtAlpcCreateResourceReserve(PortHandle: HANDLE, Flags: ULONG, MessageSize: SIZE_T, ResourceId: PALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcCreateSectionView

*Function*

```rust
fn NtAlpcCreateSectionView(PortHandle: HANDLE, Flags: ULONG, ViewAttributes: PALPC_DATA_VIEW_ATTR) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcCreateSecurityContext

*Function*

```rust
fn NtAlpcCreateSecurityContext(PortHandle: HANDLE, Flags: ULONG, SecurityAttribute: PALPC_SECURITY_ATTR) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcDeletePortSection

*Function*

```rust
fn NtAlpcDeletePortSection(PortHandle: HANDLE, Flags: ULONG, SectionHandle: ALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcDeleteResourceReserve

*Function*

```rust
fn NtAlpcDeleteResourceReserve(PortHandle: HANDLE, Flags: ULONG, ResourceId: ALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcDeleteSectionView

*Function*

```rust
fn NtAlpcDeleteSectionView(PortHandle: HANDLE, Flags: ULONG, ViewBase: PVOID) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcDeleteSecurityContext

*Function*

```rust
fn NtAlpcDeleteSecurityContext(PortHandle: HANDLE, Flags: ULONG, ContextHandle: ALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcDisconnectPort

*Function*

```rust
fn NtAlpcDisconnectPort(PortHandle: HANDLE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcImpersonateClientContainerOfPort

*Function*

```rust
fn NtAlpcImpersonateClientContainerOfPort(PortHandle: HANDLE, Message: PPORT_MESSAGE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcImpersonateClientOfPort

*Function*

```rust
fn NtAlpcImpersonateClientOfPort(PortHandle: HANDLE, Message: PPORT_MESSAGE, Flags: PVOID) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcOpenSenderProcess

*Function*

```rust
fn NtAlpcOpenSenderProcess(ProcessHandle: PHANDLE, PortHandle: HANDLE, PortMessage: PPORT_MESSAGE, Flags: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcOpenSenderThread

*Function*

```rust
fn NtAlpcOpenSenderThread(ThreadHandle: PHANDLE, PortHandle: HANDLE, PortMessage: PPORT_MESSAGE, Flags: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcQueryInformation

*Function*

```rust
fn NtAlpcQueryInformation(PortHandle: HANDLE, PortInformationClass: ALPC_PORT_INFORMATION_CLASS, PortInformation: PVOID, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcQueryInformationMessage

*Function*

```rust
fn NtAlpcQueryInformationMessage(PortHandle: HANDLE, PortMessage: PPORT_MESSAGE, MessageInformationClass: ALPC_MESSAGE_INFORMATION_CLASS, MessageInformation: PVOID, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcRevokeSecurityContext

*Function*

```rust
fn NtAlpcRevokeSecurityContext(PortHandle: HANDLE, Flags: ULONG, ContextHandle: ALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcSendWaitReceivePort

*Function*

```rust
fn NtAlpcSendWaitReceivePort(PortHandle: HANDLE, Flags: ULONG, SendMessageA: PPORT_MESSAGE, SendMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, ReceiveMessage: PPORT_MESSAGE, BufferLength: PSIZE_T, ReceiveMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntlpcapi::NtAlpcSetInformation

*Function*

```rust
fn NtAlpcSetInformation(PortHandle: HANDLE, PortInformationClass: ALPC_PORT_INFORMATION_CLASS, PortInformation: PVOID, Length: ULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtCompleteConnectPort

*Function*

```rust
fn NtCompleteConnectPort(PortHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtConnectPort

*Function*

```rust
fn NtConnectPort(PortHandle: PHANDLE, PortName: PUNICODE_STRING, SecurityQos: PSECURITY_QUALITY_OF_SERVICE, ClientView: PPORT_VIEW, ServerView: PREMOTE_PORT_VIEW, MaxMessageLength: PULONG, ConnectionInformation: PVOID, ConnectionInformationLength: PULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtCreatePort

*Function*

```rust
fn NtCreatePort(PortHandle: PHANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, MaxConnectionInfoLength: ULONG, MaxMessageLength: ULONG, MaxPoolUsage: ULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtCreateWaitablePort

*Function*

```rust
fn NtCreateWaitablePort(PortHandle: PHANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, MaxConnectionInfoLength: ULONG, MaxMessageLength: ULONG, MaxPoolUsage: ULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtImpersonateClientOfPort

*Function*

```rust
fn NtImpersonateClientOfPort(PortHandle: HANDLE, Message: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtListenPort

*Function*

```rust
fn NtListenPort(PortHandle: HANDLE, ConnectionRequest: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtQueryInformationPort

*Function*

```rust
fn NtQueryInformationPort(PortHandle: HANDLE, PortInformationClass: PORT_INFORMATION_CLASS, PortInformation: PVOID, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtReadRequestData

*Function*

```rust
fn NtReadRequestData(PortHandle: HANDLE, Message: PPORT_MESSAGE, DataEntryIndex: ULONG, Buffer: PVOID, BufferSize: SIZE_T, NumberOfBytesRead: PSIZE_T) -> NTSTATUS
```



## ntapi::ntlpcapi::NtReplyPort

*Function*

```rust
fn NtReplyPort(PortHandle: HANDLE, ReplyMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtReplyWaitReceivePort

*Function*

```rust
fn NtReplyWaitReceivePort(PortHandle: HANDLE, PortContext: *mut PVOID, ReplyMessage: PPORT_MESSAGE, ReceiveMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtReplyWaitReceivePortEx

*Function*

```rust
fn NtReplyWaitReceivePortEx(PortHandle: HANDLE, PortContext: *mut PVOID, ReplyMessage: PPORT_MESSAGE, ReceiveMessage: PPORT_MESSAGE, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntlpcapi::NtReplyWaitReplyPort

*Function*

```rust
fn NtReplyWaitReplyPort(PortHandle: HANDLE, ReplyMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtRequestPort

*Function*

```rust
fn NtRequestPort(PortHandle: HANDLE, RequestMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtRequestWaitReplyPort

*Function*

```rust
fn NtRequestWaitReplyPort(PortHandle: HANDLE, RequestMessage: PPORT_MESSAGE, ReplyMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntlpcapi::NtSecureConnectPort

*Function*

```rust
fn NtSecureConnectPort(PortHandle: PHANDLE, PortName: PUNICODE_STRING, SecurityQos: PSECURITY_QUALITY_OF_SERVICE, ClientView: PPORT_VIEW, RequiredServerSid: PSID, ServerView: PREMOTE_PORT_VIEW, MaxMessageLength: PULONG, ConnectionInformation: PVOID, ConnectionInformationLength: PULONG) -> NTSTATUS
```



## ntapi::ntlpcapi::NtWriteRequestData

*Function*

```rust
fn NtWriteRequestData(PortHandle: HANDLE, Message: PPORT_MESSAGE, DataEntryIndex: ULONG, Buffer: PVOID, BufferSize: SIZE_T, NumberOfBytesWritten: PSIZE_T) -> NTSTATUS
```



## ntapi::ntlpcapi::PALPC_BASIC_INFORMATION

*Type Alias*: `*mut ALPC_BASIC_INFORMATION`



## ntapi::ntlpcapi::PALPC_COMPLETION_LIST_HEADER

*Type Alias*: `*mut ALPC_COMPLETION_LIST_HEADER`



## ntapi::ntlpcapi::PALPC_COMPLETION_LIST_STATE

*Type Alias*: `*mut ALPC_COMPLETION_LIST_STATE`



## ntapi::ntlpcapi::PALPC_CONTEXT_ATTR

*Type Alias*: `*mut ALPC_CONTEXT_ATTR`



## ntapi::ntlpcapi::PALPC_DATA_VIEW_ATTR

*Type Alias*: `*mut ALPC_DATA_VIEW_ATTR`



## ntapi::ntlpcapi::PALPC_HANDLE

*Type Alias*: `*mut winapi::shared::ntdef::HANDLE`



## ntapi::ntlpcapi::PALPC_HANDLE_ATTR

*Type Alias*: `*mut ALPC_HANDLE_ATTR`



## ntapi::ntlpcapi::PALPC_HANDLE_ATTR32

*Type Alias*: `*mut ALPC_HANDLE_ATTR32`



## ntapi::ntlpcapi::PALPC_MESSAGE_ATTRIBUTES

*Type Alias*: `*mut ALPC_MESSAGE_ATTRIBUTES`



## ntapi::ntlpcapi::PALPC_MESSAGE_HANDLE_INFORMATION

*Type Alias*: `*mut ALPC_MESSAGE_HANDLE_INFORMATION`



## ntapi::ntlpcapi::PALPC_MESSAGE_INFORMATION_CLASS

*Type Alias*: `*mut ALPC_MESSAGE_INFORMATION_CLASS`



## ntapi::ntlpcapi::PALPC_PORT_ASSOCIATE_COMPLETION_PORT

*Type Alias*: `*mut ALPC_PORT_ASSOCIATE_COMPLETION_PORT`



## ntapi::ntlpcapi::PALPC_PORT_ATTRIBUTES

*Type Alias*: `*mut ALPC_PORT_ATTRIBUTES`



## ntapi::ntlpcapi::PALPC_PORT_COMPLETION_LIST_INFORMATION

*Type Alias*: `*mut ALPC_PORT_COMPLETION_LIST_INFORMATION`



## ntapi::ntlpcapi::PALPC_PORT_MESSAGE_ZONE_INFORMATION

*Type Alias*: `*mut ALPC_PORT_MESSAGE_ZONE_INFORMATION`



## ntapi::ntlpcapi::PALPC_SECURITY_ATTR

*Type Alias*: `*mut ALPC_SECURITY_ATTR`



## ntapi::ntlpcapi::PALPC_SERVER_INFORMATION

*Type Alias*: `*mut ALPC_SERVER_INFORMATION`



## ntapi::ntlpcapi::PLPC_CLIENT_DIED_MSG

*Type Alias*: `*mut LPC_CLIENT_DIED_MSG`



## ntapi::ntlpcapi::PLPC_CLIENT_DIED_MSG64

*Type Alias*: `*mut LPC_CLIENT_DIED_MSG64`



## ntapi::ntlpcapi::PORT_ALL_ACCESS

*Constant*: `u32`



## ntapi::ntlpcapi::PORT_CONNECT

*Constant*: `u32`



## ntapi::ntlpcapi::PORT_DATA_ENTRY

*Struct*

**Fields:**
- `Base: winapi::shared::ntdef::PVOID`
- `Size: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_DATA_ENTRY`



## ntapi::ntlpcapi::PORT_DATA_INFORMATION

*Struct*

**Fields:**
- `CountDataEntries: winapi::shared::ntdef::ULONG`
- `DataEntries: [PORT_DATA_ENTRY; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_DATA_INFORMATION`



## ntapi::ntlpcapi::PORT_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntlpcapi::PORT_MAXIMUM_MESSAGE_LENGTH

*Constant*: `u32`



## ntapi::ntlpcapi::PORT_MESSAGE

*Struct*

**Fields:**
- `u1: PORT_MESSAGE_u1`
- `u2: PORT_MESSAGE_u2`
- `u3: PORT_MESSAGE_u3`
- `MessageId: winapi::shared::ntdef::ULONG`
- `u4: PORT_MESSAGE_u4`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE`



## ntapi::ntlpcapi::PORT_MESSAGE64

*Struct*

**Fields:**
- `u1: PORT_MESSAGE64_u1`
- `u2: PORT_MESSAGE64_u2`
- `u3: PORT_MESSAGE64_u3`
- `MessageId: winapi::shared::ntdef::ULONG`
- `u4: PORT_MESSAGE64_u4`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE64`



## ntapi::ntlpcapi::PORT_MESSAGE64_u1

*Union*

**Fields:**
- `s: PORT_MESSAGE64_u1_s`
- `Length: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE64_u1`



## ntapi::ntlpcapi::PORT_MESSAGE64_u1_s

*Struct*

**Fields:**
- `DataLength: winapi::shared::ntdef::CSHORT`
- `TotalLength: winapi::shared::ntdef::CSHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE64_u1_s`



## ntapi::ntlpcapi::PORT_MESSAGE64_u2

*Union*

**Fields:**
- `s: PORT_MESSAGE64_u2_s`
- `ZeroInit: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE64_u2`



## ntapi::ntlpcapi::PORT_MESSAGE64_u2_s

*Struct*

**Fields:**
- `Type: winapi::shared::ntdef::CSHORT`
- `DataInfoOffset: winapi::shared::ntdef::CSHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE64_u2_s`



## ntapi::ntlpcapi::PORT_MESSAGE64_u3

*Union*

**Fields:**
- `ClientId: crate::ntapi_base::CLIENT_ID64`
- `DoNotUseThisField: winapi::ctypes::c_double`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE64_u3`



## ntapi::ntlpcapi::PORT_MESSAGE64_u4

*Union*

**Fields:**
- `ClientViewSize: winapi::shared::ntdef::ULONGLONG`
- `CallbackId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE64_u4`



## ntapi::ntlpcapi::PORT_MESSAGE_u1

*Union*

**Fields:**
- `s: PORT_MESSAGE_u1_s`
- `Length: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE_u1`



## ntapi::ntlpcapi::PORT_MESSAGE_u1_s

*Struct*

**Fields:**
- `DataLength: winapi::shared::ntdef::CSHORT`
- `TotalLength: winapi::shared::ntdef::CSHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE_u1_s`



## ntapi::ntlpcapi::PORT_MESSAGE_u2

*Union*

**Fields:**
- `s: PORT_MESSAGE_u2_s`
- `ZeroInit: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE_u2`



## ntapi::ntlpcapi::PORT_MESSAGE_u2_s

*Struct*

**Fields:**
- `Type: winapi::shared::ntdef::CSHORT`
- `DataInfoOffset: winapi::shared::ntdef::CSHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE_u2_s`



## ntapi::ntlpcapi::PORT_MESSAGE_u3

*Union*

**Fields:**
- `ClientId: crate::ntapi_base::CLIENT_ID`
- `DoNotUseThisField: winapi::ctypes::c_double`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE_u3`



## ntapi::ntlpcapi::PORT_MESSAGE_u4

*Union*

**Fields:**
- `ClientViewSize: winapi::shared::basetsd::SIZE_T`
- `CallbackId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_MESSAGE_u4`



## ntapi::ntlpcapi::PORT_TOTAL_MAXIMUM_MESSAGE_LENGTH

*Constant*: `u32`



## ntapi::ntlpcapi::PORT_VALID_OBJECT_ATTRIBUTES

*Constant*: `u32`



## ntapi::ntlpcapi::PORT_VIEW

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `SectionHandle: winapi::shared::ntdef::HANDLE`
- `SectionOffset: winapi::shared::ntdef::ULONG`
- `ViewSize: winapi::shared::basetsd::SIZE_T`
- `ViewBase: winapi::shared::ntdef::PVOID`
- `ViewRemoteBase: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_VIEW`



## ntapi::ntlpcapi::PORT_VIEW64

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `SectionHandle: winapi::shared::ntdef::ULONGLONG`
- `SectionOffset: winapi::shared::ntdef::ULONG`
- `ViewSize: winapi::shared::ntdef::ULONGLONG`
- `ViewBase: winapi::shared::ntdef::ULONGLONG`
- `ViewRemoteBase: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PORT_VIEW64`



## ntapi::ntlpcapi::PPORT_DATA_ENTRY

*Type Alias*: `*mut PORT_DATA_ENTRY`



## ntapi::ntlpcapi::PPORT_DATA_INFORMATION

*Type Alias*: `*mut PORT_DATA_INFORMATION`



## ntapi::ntlpcapi::PPORT_MESSAGE

*Type Alias*: `*mut PORT_MESSAGE`



## ntapi::ntlpcapi::PPORT_MESSAGE64

*Type Alias*: `*mut PORT_MESSAGE64`



## ntapi::ntlpcapi::PPORT_VIEW

*Type Alias*: `*mut PORT_VIEW`



## ntapi::ntlpcapi::PPORT_VIEW64

*Type Alias*: `*mut PORT_VIEW64`



## ntapi::ntlpcapi::PREMOTE_PORT_VIEW

*Type Alias*: `*mut REMOTE_PORT_VIEW`



## ntapi::ntlpcapi::PREMOTE_PORT_VIEW64

*Type Alias*: `*mut REMOTE_PORT_VIEW64`



## ntapi::ntlpcapi::PortBasicInformation

*Constant*: `PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::PortDumpInformation

*Constant*: `PORT_INFORMATION_CLASS`



## ntapi::ntlpcapi::REMOTE_PORT_VIEW

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `ViewSize: winapi::shared::basetsd::SIZE_T`
- `ViewBase: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REMOTE_PORT_VIEW`



## ntapi::ntlpcapi::REMOTE_PORT_VIEW64

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `ViewSize: winapi::shared::ntdef::ULONGLONG`
- `ViewBase: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REMOTE_PORT_VIEW64`



