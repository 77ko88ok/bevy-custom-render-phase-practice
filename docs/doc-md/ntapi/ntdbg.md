**ntapi > ntdbg**

# Module: ntdbg

## Contents

**Structs**

- [`DBGKM_CREATE_PROCESS`](#dbgkm_create_process)
- [`DBGKM_CREATE_THREAD`](#dbgkm_create_thread)
- [`DBGKM_EXCEPTION`](#dbgkm_exception)
- [`DBGKM_EXIT_PROCESS`](#dbgkm_exit_process)
- [`DBGKM_EXIT_THREAD`](#dbgkm_exit_thread)
- [`DBGKM_LOAD_DLL`](#dbgkm_load_dll)
- [`DBGKM_UNLOAD_DLL`](#dbgkm_unload_dll)
- [`DBGUI_CREATE_PROCESS`](#dbgui_create_process)
- [`DBGUI_CREATE_THREAD`](#dbgui_create_thread)
- [`DBGUI_WAIT_STATE_CHANGE`](#dbgui_wait_state_change)

**Unions**

- [`DBGUI_WAIT_STATE_CHANGE_StateInfo`](#dbgui_wait_state_change_stateinfo)

**Functions**

- [`DbgBreakPoint`](#dbgbreakpoint)
- [`DbgBreakPointWithStatus`](#dbgbreakpointwithstatus)
- [`DbgPrint`](#dbgprint)
- [`DbgPrintEx`](#dbgprintex)
- [`DbgPrompt`](#dbgprompt)
- [`DbgQueryDebugFilterState`](#dbgquerydebugfilterstate)
- [`DbgSetDebugFilterState`](#dbgsetdebugfilterstate)
- [`DbgUiConnectToDbg`](#dbguiconnecttodbg)
- [`DbgUiContinue`](#dbguicontinue)
- [`DbgUiConvertStateChangeStructure`](#dbguiconvertstatechangestructure)
- [`DbgUiDebugActiveProcess`](#dbguidebugactiveprocess)
- [`DbgUiGetThreadDebugObject`](#dbguigetthreaddebugobject)
- [`DbgUiIssueRemoteBreakin`](#dbguiissueremotebreakin)
- [`DbgUiRemoteBreakin`](#dbguiremotebreakin)
- [`DbgUiSetThreadDebugObject`](#dbguisetthreaddebugobject)
- [`DbgUiStopDebugging`](#dbguistopdebugging)
- [`DbgUiWaitStateChange`](#dbguiwaitstatechange)
- [`DbgUserBreakPoint`](#dbguserbreakpoint)
- [`EtwEventRegister`](#etweventregister)
- [`NtCreateDebugObject`](#ntcreatedebugobject)
- [`NtDebugActiveProcess`](#ntdebugactiveprocess)
- [`NtDebugContinue`](#ntdebugcontinue)
- [`NtRemoveProcessDebug`](#ntremoveprocessdebug)
- [`NtSetInformationDebugObject`](#ntsetinformationdebugobject)
- [`NtWaitForDebugEvent`](#ntwaitfordebugevent)
- [`vDbgPrintEx`](#vdbgprintex)
- [`vDbgPrintExWithPrefix`](#vdbgprintexwithprefix)

**Constants**

- [`DBG_STATUS_BUGCHECK_FIRST`](#dbg_status_bugcheck_first)
- [`DBG_STATUS_BUGCHECK_SECOND`](#dbg_status_bugcheck_second)
- [`DBG_STATUS_CONTROL_C`](#dbg_status_control_c)
- [`DBG_STATUS_DEBUG_CONTROL`](#dbg_status_debug_control)
- [`DBG_STATUS_FATAL`](#dbg_status_fatal)
- [`DBG_STATUS_SYSRQ`](#dbg_status_sysrq)
- [`DBG_STATUS_WORKER`](#dbg_status_worker)
- [`DEBUG_ALL_ACCESS`](#debug_all_access)
- [`DEBUG_KILL_ON_CLOSE`](#debug_kill_on_close)
- [`DEBUG_PROCESS_ASSIGN`](#debug_process_assign)
- [`DEBUG_QUERY_INFORMATION`](#debug_query_information)
- [`DEBUG_READ_EVENT`](#debug_read_event)
- [`DEBUG_SET_INFORMATION`](#debug_set_information)
- [`DbgBreakpointStateChange`](#dbgbreakpointstatechange)
- [`DbgCreateProcessStateChange`](#dbgcreateprocessstatechange)
- [`DbgCreateThreadStateChange`](#dbgcreatethreadstatechange)
- [`DbgExceptionStateChange`](#dbgexceptionstatechange)
- [`DbgExitProcessStateChange`](#dbgexitprocessstatechange)
- [`DbgExitThreadStateChange`](#dbgexitthreadstatechange)
- [`DbgIdle`](#dbgidle)
- [`DbgLoadDllStateChange`](#dbgloaddllstatechange)
- [`DbgReplyPending`](#dbgreplypending)
- [`DbgSingleStepStateChange`](#dbgsinglestepstatechange)
- [`DbgUnloadDllStateChange`](#dbgunloaddllstatechange)
- [`DebugObjectKillProcessOnExitInformation`](#debugobjectkillprocessonexitinformation)
- [`DebugObjectUnusedInformation`](#debugobjectunusedinformation)
- [`MaxDebugObjectInfoClass`](#maxdebugobjectinfoclass)

**Type Aliases**

- [`DBG_STATE`](#dbg_state)
- [`DEBUGOBJECTINFOCLASS`](#debugobjectinfoclass)
- [`PDBGKM_CREATE_PROCESS`](#pdbgkm_create_process)
- [`PDBGKM_CREATE_THREAD`](#pdbgkm_create_thread)
- [`PDBGKM_EXCEPTION`](#pdbgkm_exception)
- [`PDBGKM_EXIT_PROCESS`](#pdbgkm_exit_process)
- [`PDBGKM_EXIT_THREAD`](#pdbgkm_exit_thread)
- [`PDBGKM_LOAD_DLL`](#pdbgkm_load_dll)
- [`PDBGKM_UNLOAD_DLL`](#pdbgkm_unload_dll)
- [`PDBGUI_CREATE_PROCESS`](#pdbgui_create_process)
- [`PDBGUI_CREATE_THREAD`](#pdbgui_create_thread)
- [`PDBGUI_WAIT_STATE_CHANGE`](#pdbgui_wait_state_change)
- [`PDBG_STATE`](#pdbg_state)
- [`PDEBUGOBJECTINFOCLASS`](#pdebugobjectinfoclass)
- [`PENABLECALLBACK`](#penablecallback)
- [`PREGHANDLE`](#preghandle)
- [`REGHANDLE`](#reghandle)

---

## ntapi::ntdbg::DBGKM_CREATE_PROCESS

*Struct*

**Fields:**
- `SubSystemKey: winapi::shared::ntdef::ULONG`
- `FileHandle: winapi::shared::ntdef::HANDLE`
- `BaseOfImage: winapi::shared::ntdef::PVOID`
- `DebugInfoFileOffset: winapi::shared::ntdef::ULONG`
- `DebugInfoSize: winapi::shared::ntdef::ULONG`
- `InitialThread: DBGKM_CREATE_THREAD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGKM_CREATE_PROCESS`



## ntapi::ntdbg::DBGKM_CREATE_THREAD

*Struct*

**Fields:**
- `SubSystemKey: winapi::shared::ntdef::ULONG`
- `StartAddress: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGKM_CREATE_THREAD`



## ntapi::ntdbg::DBGKM_EXCEPTION

*Struct*

**Fields:**
- `ExceptionRecord: winapi::um::winnt::EXCEPTION_RECORD`
- `FirstChance: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGKM_EXCEPTION`



## ntapi::ntdbg::DBGKM_EXIT_PROCESS

*Struct*

**Fields:**
- `ExitStatus: winapi::shared::ntdef::NTSTATUS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGKM_EXIT_PROCESS`



## ntapi::ntdbg::DBGKM_EXIT_THREAD

*Struct*

**Fields:**
- `ExitStatus: winapi::shared::ntdef::NTSTATUS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGKM_EXIT_THREAD`



## ntapi::ntdbg::DBGKM_LOAD_DLL

*Struct*

**Fields:**
- `FileHandle: winapi::shared::ntdef::HANDLE`
- `BaseOfDll: winapi::shared::ntdef::PVOID`
- `DebugInfoFileOffset: winapi::shared::ntdef::ULONG`
- `DebugInfoSize: winapi::shared::ntdef::ULONG`
- `NamePointer: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGKM_LOAD_DLL`



## ntapi::ntdbg::DBGKM_UNLOAD_DLL

*Struct*

**Fields:**
- `BaseAddress: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGKM_UNLOAD_DLL`



## ntapi::ntdbg::DBGUI_CREATE_PROCESS

*Struct*

**Fields:**
- `HandleToProcess: winapi::shared::ntdef::HANDLE`
- `HandleToThread: winapi::shared::ntdef::HANDLE`
- `NewProcess: DBGKM_CREATE_PROCESS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGUI_CREATE_PROCESS`



## ntapi::ntdbg::DBGUI_CREATE_THREAD

*Struct*

**Fields:**
- `HandleToThread: winapi::shared::ntdef::HANDLE`
- `NewThread: DBGKM_CREATE_THREAD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGUI_CREATE_THREAD`



## ntapi::ntdbg::DBGUI_WAIT_STATE_CHANGE

*Struct*

**Fields:**
- `NewState: DBG_STATE`
- `AppClientId: crate::ntapi_base::CLIENT_ID`
- `StateInfo: DBGUI_WAIT_STATE_CHANGE_StateInfo`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGUI_WAIT_STATE_CHANGE`



## ntapi::ntdbg::DBGUI_WAIT_STATE_CHANGE_StateInfo

*Union*

**Fields:**
- `Exception: DBGKM_EXCEPTION`
- `CreateThread: DBGUI_CREATE_THREAD`
- `CreateProcessInfo: DBGUI_CREATE_PROCESS`
- `ExitThread: DBGKM_EXIT_THREAD`
- `ExitProcess: DBGKM_EXIT_PROCESS`
- `LoadDll: DBGKM_LOAD_DLL`
- `UnloadDll: DBGKM_UNLOAD_DLL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DBGUI_WAIT_STATE_CHANGE_StateInfo`



## ntapi::ntdbg::DBG_STATE

*Type Alias*: `u32`



## ntapi::ntdbg::DBG_STATUS_BUGCHECK_FIRST

*Constant*: `u32`



## ntapi::ntdbg::DBG_STATUS_BUGCHECK_SECOND

*Constant*: `u32`



## ntapi::ntdbg::DBG_STATUS_CONTROL_C

*Constant*: `u32`



## ntapi::ntdbg::DBG_STATUS_DEBUG_CONTROL

*Constant*: `u32`



## ntapi::ntdbg::DBG_STATUS_FATAL

*Constant*: `u32`



## ntapi::ntdbg::DBG_STATUS_SYSRQ

*Constant*: `u32`



## ntapi::ntdbg::DBG_STATUS_WORKER

*Constant*: `u32`



## ntapi::ntdbg::DEBUGOBJECTINFOCLASS

*Type Alias*: `u32`



## ntapi::ntdbg::DEBUG_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntdbg::DEBUG_KILL_ON_CLOSE

*Constant*: `u32`



## ntapi::ntdbg::DEBUG_PROCESS_ASSIGN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntdbg::DEBUG_QUERY_INFORMATION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntdbg::DEBUG_READ_EVENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntdbg::DEBUG_SET_INFORMATION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntdbg::DbgBreakPoint

*Function*

```rust
fn DbgBreakPoint()
```



## ntapi::ntdbg::DbgBreakPointWithStatus

*Function*

```rust
fn DbgBreakPointWithStatus(Status: ULONG)
```



## ntapi::ntdbg::DbgBreakpointStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgCreateProcessStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgCreateThreadStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgExceptionStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgExitProcessStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgExitThreadStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgIdle

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgLoadDllStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgPrint

*Function*

```rust
fn DbgPrint(Format: PCSTR) -> ULONG
```



## ntapi::ntdbg::DbgPrintEx

*Function*

```rust
fn DbgPrintEx(ComponentId: ULONG, Level: ULONG, Format: PCSTR) -> ULONG
```



## ntapi::ntdbg::DbgPrompt

*Function*

```rust
fn DbgPrompt(Prompt: PCCH, Response: PCH, Length: ULONG) -> ULONG
```



## ntapi::ntdbg::DbgQueryDebugFilterState

*Function*

```rust
fn DbgQueryDebugFilterState(ComponentId: ULONG, Level: ULONG) -> NTSTATUS
```



## ntapi::ntdbg::DbgReplyPending

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgSetDebugFilterState

*Function*

```rust
fn DbgSetDebugFilterState(ComponentId: ULONG, Level: ULONG, State: BOOLEAN) -> NTSTATUS
```



## ntapi::ntdbg::DbgSingleStepStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgUiConnectToDbg

*Function*

```rust
fn DbgUiConnectToDbg() -> NTSTATUS
```



## ntapi::ntdbg::DbgUiContinue

*Function*

```rust
fn DbgUiContinue(AppClientId: PCLIENT_ID, ContinueStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntdbg::DbgUiConvertStateChangeStructure

*Function*

```rust
fn DbgUiConvertStateChangeStructure(StateChange: PDBGUI_WAIT_STATE_CHANGE, DebugEvent: LPDEBUG_EVENT) -> NTSTATUS
```



## ntapi::ntdbg::DbgUiDebugActiveProcess

*Function*

```rust
fn DbgUiDebugActiveProcess(Process: HANDLE) -> NTSTATUS
```



## ntapi::ntdbg::DbgUiGetThreadDebugObject

*Function*

```rust
fn DbgUiGetThreadDebugObject() -> HANDLE
```



## ntapi::ntdbg::DbgUiIssueRemoteBreakin

*Function*

```rust
fn DbgUiIssueRemoteBreakin(Process: HANDLE) -> NTSTATUS
```



## ntapi::ntdbg::DbgUiRemoteBreakin

*Function*

```rust
fn DbgUiRemoteBreakin(Context: PVOID)
```



## ntapi::ntdbg::DbgUiSetThreadDebugObject

*Function*

```rust
fn DbgUiSetThreadDebugObject(DebugObject: HANDLE)
```



## ntapi::ntdbg::DbgUiStopDebugging

*Function*

```rust
fn DbgUiStopDebugging(Process: HANDLE) -> NTSTATUS
```



## ntapi::ntdbg::DbgUiWaitStateChange

*Function*

```rust
fn DbgUiWaitStateChange(StateChange: PDBGUI_WAIT_STATE_CHANGE, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntdbg::DbgUnloadDllStateChange

*Constant*: `DBG_STATE`



## ntapi::ntdbg::DbgUserBreakPoint

*Function*

```rust
fn DbgUserBreakPoint()
```



## ntapi::ntdbg::DebugObjectKillProcessOnExitInformation

*Constant*: `DEBUGOBJECTINFOCLASS`



## ntapi::ntdbg::DebugObjectUnusedInformation

*Constant*: `DEBUGOBJECTINFOCLASS`



## ntapi::ntdbg::EtwEventRegister

*Function*

```rust
fn EtwEventRegister(ProviderId: LPCGUID, EnableCallback: PENABLECALLBACK, CallbackContext: PVOID, RegHandle: PREGHANDLE) -> NTSTATUS
```



## ntapi::ntdbg::MaxDebugObjectInfoClass

*Constant*: `DEBUGOBJECTINFOCLASS`



## ntapi::ntdbg::NtCreateDebugObject

*Function*

```rust
fn NtCreateDebugObject(DebugObjectHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntdbg::NtDebugActiveProcess

*Function*

```rust
fn NtDebugActiveProcess(ProcessHandle: HANDLE, DebugObjectHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntdbg::NtDebugContinue

*Function*

```rust
fn NtDebugContinue(DebugObjectHandle: HANDLE, ClientId: PCLIENT_ID, ContinueStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntdbg::NtRemoveProcessDebug

*Function*

```rust
fn NtRemoveProcessDebug(ProcessHandle: HANDLE, DebugObjectHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntdbg::NtSetInformationDebugObject

*Function*

```rust
fn NtSetInformationDebugObject(DebugObjectHandle: HANDLE, DebugObjectInformationClass: DEBUGOBJECTINFOCLASS, DebugInformation: PVOID, DebugInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntdbg::NtWaitForDebugEvent

*Function*

```rust
fn NtWaitForDebugEvent(DebugObjectHandle: HANDLE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER, WaitStateChange: PVOID) -> NTSTATUS
```



## ntapi::ntdbg::PDBGKM_CREATE_PROCESS

*Type Alias*: `*mut DBGKM_CREATE_PROCESS`



## ntapi::ntdbg::PDBGKM_CREATE_THREAD

*Type Alias*: `*mut DBGKM_CREATE_THREAD`



## ntapi::ntdbg::PDBGKM_EXCEPTION

*Type Alias*: `*mut DBGKM_EXCEPTION`



## ntapi::ntdbg::PDBGKM_EXIT_PROCESS

*Type Alias*: `*mut DBGKM_EXIT_PROCESS`



## ntapi::ntdbg::PDBGKM_EXIT_THREAD

*Type Alias*: `*mut DBGKM_EXIT_THREAD`



## ntapi::ntdbg::PDBGKM_LOAD_DLL

*Type Alias*: `*mut DBGKM_LOAD_DLL`



## ntapi::ntdbg::PDBGKM_UNLOAD_DLL

*Type Alias*: `*mut DBGKM_UNLOAD_DLL`



## ntapi::ntdbg::PDBGUI_CREATE_PROCESS

*Type Alias*: `*mut DBGUI_CREATE_PROCESS`



## ntapi::ntdbg::PDBGUI_CREATE_THREAD

*Type Alias*: `*mut DBGUI_CREATE_THREAD`



## ntapi::ntdbg::PDBGUI_WAIT_STATE_CHANGE

*Type Alias*: `*mut DBGUI_WAIT_STATE_CHANGE`



## ntapi::ntdbg::PDBG_STATE

*Type Alias*: `*mut DBG_STATE`



## ntapi::ntdbg::PDEBUGOBJECTINFOCLASS

*Type Alias*: `*mut DEBUGOBJECTINFOCLASS`



## ntapi::ntdbg::PENABLECALLBACK

*Type Alias*: `Option<fn(...)>`



## ntapi::ntdbg::PREGHANDLE

*Type Alias*: `*mut winapi::shared::ntdef::ULONGLONG`



## ntapi::ntdbg::REGHANDLE

*Type Alias*: `winapi::shared::ntdef::ULONGLONG`



## ntapi::ntdbg::vDbgPrintEx

*Function*

```rust
fn vDbgPrintEx(ComponentId: ULONG, Level: ULONG, Format: PCCH, arglist: va_list) -> ULONG
```



## ntapi::ntdbg::vDbgPrintExWithPrefix

*Function*

```rust
fn vDbgPrintExWithPrefix(Prefix: PCH, ComponentId: ULONG, Level: ULONG, Format: PCCH, arglist: va_list) -> ULONG
```



