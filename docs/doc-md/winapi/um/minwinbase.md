**winapi > um > minwinbase**

# Module: um::minwinbase

## Contents

**Structs**

- [`CREATE_PROCESS_DEBUG_INFO`](#create_process_debug_info)
- [`CREATE_THREAD_DEBUG_INFO`](#create_thread_debug_info)
- [`DEBUG_EVENT`](#debug_event)
- [`DEBUG_EVENT_u`](#debug_event_u)
- [`EXCEPTION_DEBUG_INFO`](#exception_debug_info)
- [`EXIT_PROCESS_DEBUG_INFO`](#exit_process_debug_info)
- [`EXIT_THREAD_DEBUG_INFO`](#exit_thread_debug_info)
- [`LOAD_DLL_DEBUG_INFO`](#load_dll_debug_info)
- [`OUTPUT_DEBUG_STRING_INFO`](#output_debug_string_info)
- [`OVERLAPPED`](#overlapped)
- [`OVERLAPPED_ENTRY`](#overlapped_entry)
- [`OVERLAPPED_u`](#overlapped_u)
- [`OVERLAPPED_u_s`](#overlapped_u_s)
- [`PROCESS_HEAP_ENTRY`](#process_heap_entry)
- [`PROCESS_HEAP_ENTRY_Block`](#process_heap_entry_block)
- [`PROCESS_HEAP_ENTRY_Region`](#process_heap_entry_region)
- [`PROCESS_HEAP_ENTRY_u`](#process_heap_entry_u)
- [`REASON_CONTEXT`](#reason_context)
- [`REASON_CONTEXT_Detailed`](#reason_context_detailed)
- [`REASON_CONTEXT_Reason`](#reason_context_reason)
- [`RIP_INFO`](#rip_info)
- [`SECURITY_ATTRIBUTES`](#security_attributes)
- [`SYSTEMTIME`](#systemtime)
- [`UNLOAD_DLL_DEBUG_INFO`](#unload_dll_debug_info)
- [`WIN32_FIND_DATAA`](#win32_find_dataa)
- [`WIN32_FIND_DATAW`](#win32_find_dataw)

**Constants**

- [`CONTROL_C_EXIT`](#control_c_exit)
- [`CREATE_PROCESS_DEBUG_EVENT`](#create_process_debug_event)
- [`CREATE_THREAD_DEBUG_EVENT`](#create_thread_debug_event)
- [`EXCEPTION_ACCESS_VIOLATION`](#exception_access_violation)
- [`EXCEPTION_ARRAY_BOUNDS_EXCEEDED`](#exception_array_bounds_exceeded)
- [`EXCEPTION_BREAKPOINT`](#exception_breakpoint)
- [`EXCEPTION_DATATYPE_MISALIGNMENT`](#exception_datatype_misalignment)
- [`EXCEPTION_DEBUG_EVENT`](#exception_debug_event)
- [`EXCEPTION_FLT_DENORMAL_OPERAND`](#exception_flt_denormal_operand)
- [`EXCEPTION_FLT_DIVIDE_BY_ZERO`](#exception_flt_divide_by_zero)
- [`EXCEPTION_FLT_INEXACT_RESULT`](#exception_flt_inexact_result)
- [`EXCEPTION_FLT_INVALID_OPERATION`](#exception_flt_invalid_operation)
- [`EXCEPTION_FLT_OVERFLOW`](#exception_flt_overflow)
- [`EXCEPTION_FLT_STACK_CHECK`](#exception_flt_stack_check)
- [`EXCEPTION_FLT_UNDERFLOW`](#exception_flt_underflow)
- [`EXCEPTION_GUARD_PAGE`](#exception_guard_page)
- [`EXCEPTION_ILLEGAL_INSTRUCTION`](#exception_illegal_instruction)
- [`EXCEPTION_INT_DIVIDE_BY_ZERO`](#exception_int_divide_by_zero)
- [`EXCEPTION_INT_OVERFLOW`](#exception_int_overflow)
- [`EXCEPTION_INVALID_DISPOSITION`](#exception_invalid_disposition)
- [`EXCEPTION_INVALID_HANDLE`](#exception_invalid_handle)
- [`EXCEPTION_IN_PAGE_ERROR`](#exception_in_page_error)
- [`EXCEPTION_NONCONTINUABLE_EXCEPTION`](#exception_noncontinuable_exception)
- [`EXCEPTION_POSSIBLE_DEADLOCK`](#exception_possible_deadlock)
- [`EXCEPTION_PRIV_INSTRUCTION`](#exception_priv_instruction)
- [`EXCEPTION_SINGLE_STEP`](#exception_single_step)
- [`EXCEPTION_STACK_OVERFLOW`](#exception_stack_overflow)
- [`EXIT_PROCESS_DEBUG_EVENT`](#exit_process_debug_event)
- [`EXIT_THREAD_DEBUG_EVENT`](#exit_thread_debug_event)
- [`FIND_FIRST_EX_CASE_SENSITIVE`](#find_first_ex_case_sensitive)
- [`FIND_FIRST_EX_LARGE_FETCH`](#find_first_ex_large_fetch)
- [`FileAlignmentInfo`](#filealignmentinfo)
- [`FileAllocationInfo`](#fileallocationinfo)
- [`FileAttributeTagInfo`](#fileattributetaginfo)
- [`FileBasicInfo`](#filebasicinfo)
- [`FileCompressionInfo`](#filecompressioninfo)
- [`FileDispositionInfo`](#filedispositioninfo)
- [`FileDispositionInfoEx`](#filedispositioninfoex)
- [`FileEndOfFileInfo`](#fileendoffileinfo)
- [`FileFullDirectoryInfo`](#filefulldirectoryinfo)
- [`FileFullDirectoryRestartInfo`](#filefulldirectoryrestartinfo)
- [`FileIdBothDirectoryInfo`](#fileidbothdirectoryinfo)
- [`FileIdBothDirectoryRestartInfo`](#fileidbothdirectoryrestartinfo)
- [`FileIdExtdDirectoryInfo`](#fileidextddirectoryinfo)
- [`FileIdExtdDirectoryRestartInfo`](#fileidextddirectoryrestartinfo)
- [`FileIdInfo`](#fileidinfo)
- [`FileIoPriorityHintInfo`](#fileiopriorityhintinfo)
- [`FileNameInfo`](#filenameinfo)
- [`FileRemoteProtocolInfo`](#fileremoteprotocolinfo)
- [`FileRenameInfo`](#filerenameinfo)
- [`FileRenameInfoEx`](#filerenameinfoex)
- [`FileStandardInfo`](#filestandardinfo)
- [`FileStorageInfo`](#filestorageinfo)
- [`FileStreamInfo`](#filestreaminfo)
- [`FindExInfoBasic`](#findexinfobasic)
- [`FindExInfoMaxInfoLevel`](#findexinfomaxinfolevel)
- [`FindExInfoStandard`](#findexinfostandard)
- [`FindExSearchLimitToDevices`](#findexsearchlimittodevices)
- [`FindExSearchLimitToDirectories`](#findexsearchlimittodirectories)
- [`FindExSearchMaxSearchOp`](#findexsearchmaxsearchop)
- [`FindExSearchNameMatch`](#findexsearchnamematch)
- [`GetFileExInfoStandard`](#getfileexinfostandard)
- [`GetFileExMaxInfoLevel`](#getfileexmaxinfolevel)
- [`LHND`](#lhnd)
- [`LMEM_DISCARDABLE`](#lmem_discardable)
- [`LMEM_DISCARDED`](#lmem_discarded)
- [`LMEM_FIXED`](#lmem_fixed)
- [`LMEM_INVALID_HANDLE`](#lmem_invalid_handle)
- [`LMEM_LOCKCOUNT`](#lmem_lockcount)
- [`LMEM_MODIFY`](#lmem_modify)
- [`LMEM_MOVEABLE`](#lmem_moveable)
- [`LMEM_NOCOMPACT`](#lmem_nocompact)
- [`LMEM_NODISCARD`](#lmem_nodiscard)
- [`LMEM_VALID_FLAGS`](#lmem_valid_flags)
- [`LMEM_ZEROINIT`](#lmem_zeroinit)
- [`LOAD_DLL_DEBUG_EVENT`](#load_dll_debug_event)
- [`LOCKFILE_EXCLUSIVE_LOCK`](#lockfile_exclusive_lock)
- [`LOCKFILE_FAIL_IMMEDIATELY`](#lockfile_fail_immediately)
- [`LPTR`](#lptr)
- [`MaximumFileInfoByHandleClass`](#maximumfileinfobyhandleclass)
- [`NONZEROLHND`](#nonzerolhnd)
- [`NONZEROLPTR`](#nonzerolptr)
- [`NUMA_NO_PREFERRED_NODE`](#numa_no_preferred_node)
- [`OUTPUT_DEBUG_STRING_EVENT`](#output_debug_string_event)
- [`PROCESS_HEAP_ENTRY_BUSY`](#process_heap_entry_busy)
- [`PROCESS_HEAP_ENTRY_DDESHARE`](#process_heap_entry_ddeshare)
- [`PROCESS_HEAP_ENTRY_MOVEABLE`](#process_heap_entry_moveable)
- [`PROCESS_HEAP_REGION`](#process_heap_region)
- [`PROCESS_HEAP_SEG_ALLOC`](#process_heap_seg_alloc)
- [`PROCESS_HEAP_UNCOMMITTED_RANGE`](#process_heap_uncommitted_range)
- [`RIP_EVENT`](#rip_event)
- [`STILL_ACTIVE`](#still_active)
- [`UNLOAD_DLL_DEBUG_EVENT`](#unload_dll_debug_event)

**Type Aliases**

- [`CRITICAL_SECTION`](#critical_section)
- [`CRITICAL_SECTION_DEBUG`](#critical_section_debug)
- [`FILE_INFO_BY_HANDLE_CLASS`](#file_info_by_handle_class)
- [`FINDEX_INFO_LEVELS`](#findex_info_levels)
- [`FINDEX_SEARCH_OPS`](#findex_search_ops)
- [`GET_FILEEX_INFO_LEVELS`](#get_fileex_info_levels)
- [`LPCONTEXT`](#lpcontext)
- [`LPCREATE_PROCESS_DEBUG_INFO`](#lpcreate_process_debug_info)
- [`LPCREATE_THREAD_DEBUG_INFO`](#lpcreate_thread_debug_info)
- [`LPCRITICAL_SECTION`](#lpcritical_section)
- [`LPCRITICAL_SECTION_DEBUG`](#lpcritical_section_debug)
- [`LPDEBUG_EVENT`](#lpdebug_event)
- [`LPENCLAVE_ROUTINE`](#lpenclave_routine)
- [`LPEXCEPTION_DEBUG_INFO`](#lpexception_debug_info)
- [`LPEXIT_PROCESS_DEBUG_INFO`](#lpexit_process_debug_info)
- [`LPEXIT_THREAD_DEBUG_INFO`](#lpexit_thread_debug_info)
- [`LPLOAD_DLL_DEBUG_INFO`](#lpload_dll_debug_info)
- [`LPOUTPUT_DEBUG_STRING_INFO`](#lpoutput_debug_string_info)
- [`LPOVERLAPPED`](#lpoverlapped)
- [`LPOVERLAPPED_COMPLETION_ROUTINE`](#lpoverlapped_completion_routine)
- [`LPOVERLAPPED_ENTRY`](#lpoverlapped_entry)
- [`LPPROCESS_HEAP_ENTRY`](#lpprocess_heap_entry)
- [`LPRIP_INFO`](#lprip_info)
- [`LPSECURITY_ATTRIBUTES`](#lpsecurity_attributes)
- [`LPSYSTEMTIME`](#lpsystemtime)
- [`LPTHREAD_START_ROUTINE`](#lpthread_start_routine)
- [`LPUNLOAD_DLL_DEBUG_INFO`](#lpunload_dll_debug_info)
- [`LPWIN32_FIND_DATAA`](#lpwin32_find_dataa)
- [`LPWIN32_FIND_DATAW`](#lpwin32_find_dataw)
- [`PCRITICAL_SECTION`](#pcritical_section)
- [`PCRITICAL_SECTION_DEBUG`](#pcritical_section_debug)
- [`PENCLAVE_ROUTINE`](#penclave_routine)
- [`PFILE_INFO_BY_HANDLE_CLASS`](#pfile_info_by_handle_class)
- [`PPROCESS_HEAP_ENTRY`](#pprocess_heap_entry)
- [`PREASON_CONTEXT`](#preason_context)
- [`PSECURITY_ATTRIBUTES`](#psecurity_attributes)
- [`PSYSTEMTIME`](#psystemtime)
- [`PTHREAD_START_ROUTINE`](#pthread_start_routine)
- [`PWIN32_FIND_DATAA`](#pwin32_find_dataa)
- [`PWIN32_FIND_DATAW`](#pwin32_find_dataw)

---

## winapi::um::minwinbase::CONTROL_C_EXIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::CREATE_PROCESS_DEBUG_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::CREATE_PROCESS_DEBUG_INFO

*Struct*

**Fields:**
- `hFile: um::winnt::HANDLE`
- `hProcess: um::winnt::HANDLE`
- `hThread: um::winnt::HANDLE`
- `lpBaseOfImage: shared::minwindef::LPVOID`
- `dwDebugInfoFileOffset: shared::minwindef::DWORD`
- `nDebugInfoSize: shared::minwindef::DWORD`
- `lpThreadLocalBase: shared::minwindef::LPVOID`
- `lpStartAddress: LPTHREAD_START_ROUTINE`
- `lpImageName: shared::minwindef::LPVOID`
- `fUnicode: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREATE_PROCESS_DEBUG_INFO`



## winapi::um::minwinbase::CREATE_THREAD_DEBUG_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::CREATE_THREAD_DEBUG_INFO

*Struct*

**Fields:**
- `hThread: um::winnt::HANDLE`
- `lpThreadLocalBase: shared::minwindef::LPVOID`
- `lpStartAddress: LPTHREAD_START_ROUTINE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREATE_THREAD_DEBUG_INFO`



## winapi::um::minwinbase::CRITICAL_SECTION

*Type Alias*: `um::winnt::RTL_CRITICAL_SECTION`



## winapi::um::minwinbase::CRITICAL_SECTION_DEBUG

*Type Alias*: `um::winnt::RTL_CRITICAL_SECTION_DEBUG`



## winapi::um::minwinbase::DEBUG_EVENT

*Struct*

**Fields:**
- `dwDebugEventCode: shared::minwindef::DWORD`
- `dwProcessId: shared::minwindef::DWORD`
- `dwThreadId: shared::minwindef::DWORD`
- `u: DEBUG_EVENT_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DEBUG_EVENT`



## winapi::um::minwinbase::DEBUG_EVENT_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Exception(self: &Self) -> &EXCEPTION_DEBUG_INFO`
- `fn Exception_mut(self: & mut Self) -> & mut EXCEPTION_DEBUG_INFO`
- `fn CreateThread(self: &Self) -> &CREATE_THREAD_DEBUG_INFO`
- `fn CreateThread_mut(self: & mut Self) -> & mut CREATE_THREAD_DEBUG_INFO`
- `fn CreateProcessInfo(self: &Self) -> &CREATE_PROCESS_DEBUG_INFO`
- `fn CreateProcessInfo_mut(self: & mut Self) -> & mut CREATE_PROCESS_DEBUG_INFO`
- `fn ExitThread(self: &Self) -> &EXIT_THREAD_DEBUG_INFO`
- `fn ExitThread_mut(self: & mut Self) -> & mut EXIT_THREAD_DEBUG_INFO`
- `fn ExitProcess(self: &Self) -> &EXIT_PROCESS_DEBUG_INFO`
- `fn ExitProcess_mut(self: & mut Self) -> & mut EXIT_PROCESS_DEBUG_INFO`
- `fn LoadDll(self: &Self) -> &LOAD_DLL_DEBUG_INFO`
- `fn LoadDll_mut(self: & mut Self) -> & mut LOAD_DLL_DEBUG_INFO`
- `fn UnloadDll(self: &Self) -> &UNLOAD_DLL_DEBUG_INFO`
- `fn UnloadDll_mut(self: & mut Self) -> & mut UNLOAD_DLL_DEBUG_INFO`
- `fn DebugString(self: &Self) -> &OUTPUT_DEBUG_STRING_INFO`
- `fn DebugString_mut(self: & mut Self) -> & mut OUTPUT_DEBUG_STRING_INFO`
- `fn RipInfo(self: &Self) -> &RIP_INFO`
- `fn RipInfo_mut(self: & mut Self) -> & mut RIP_INFO`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DEBUG_EVENT_u`



## winapi::um::minwinbase::EXCEPTION_ACCESS_VIOLATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_ARRAY_BOUNDS_EXCEEDED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_BREAKPOINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_DATATYPE_MISALIGNMENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_DEBUG_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_DEBUG_INFO

*Struct*

**Fields:**
- `ExceptionRecord: um::winnt::EXCEPTION_RECORD`
- `dwFirstChance: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EXCEPTION_DEBUG_INFO`



## winapi::um::minwinbase::EXCEPTION_FLT_DENORMAL_OPERAND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_FLT_DIVIDE_BY_ZERO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_FLT_INEXACT_RESULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_FLT_INVALID_OPERATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_FLT_OVERFLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_FLT_STACK_CHECK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_FLT_UNDERFLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_GUARD_PAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_ILLEGAL_INSTRUCTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_INT_DIVIDE_BY_ZERO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_INT_OVERFLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_INVALID_DISPOSITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_INVALID_HANDLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_IN_PAGE_ERROR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_NONCONTINUABLE_EXCEPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_POSSIBLE_DEADLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_PRIV_INSTRUCTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_SINGLE_STEP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXCEPTION_STACK_OVERFLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXIT_PROCESS_DEBUG_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXIT_PROCESS_DEBUG_INFO

*Struct*

**Fields:**
- `dwExitCode: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EXIT_PROCESS_DEBUG_INFO`



## winapi::um::minwinbase::EXIT_THREAD_DEBUG_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::EXIT_THREAD_DEBUG_INFO

*Struct*

**Fields:**
- `dwExitCode: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EXIT_THREAD_DEBUG_INFO`



## winapi::um::minwinbase::FILE_INFO_BY_HANDLE_CLASS

*Type Alias*: `u32`



## winapi::um::minwinbase::FINDEX_INFO_LEVELS

*Type Alias*: `u32`



## winapi::um::minwinbase::FINDEX_SEARCH_OPS

*Type Alias*: `u32`



## winapi::um::minwinbase::FIND_FIRST_EX_CASE_SENSITIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::FIND_FIRST_EX_LARGE_FETCH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::FileAlignmentInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileAllocationInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileAttributeTagInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileBasicInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileCompressionInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileDispositionInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileDispositionInfoEx

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileEndOfFileInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileFullDirectoryInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileFullDirectoryRestartInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileIdBothDirectoryInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileIdBothDirectoryRestartInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileIdExtdDirectoryInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileIdExtdDirectoryRestartInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileIdInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileIoPriorityHintInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileNameInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileRemoteProtocolInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileRenameInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileRenameInfoEx

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileStandardInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileStorageInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FileStreamInfo

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::FindExInfoBasic

*Constant*: `FINDEX_INFO_LEVELS`



## winapi::um::minwinbase::FindExInfoMaxInfoLevel

*Constant*: `FINDEX_INFO_LEVELS`



## winapi::um::minwinbase::FindExInfoStandard

*Constant*: `FINDEX_INFO_LEVELS`



## winapi::um::minwinbase::FindExSearchLimitToDevices

*Constant*: `FINDEX_SEARCH_OPS`



## winapi::um::minwinbase::FindExSearchLimitToDirectories

*Constant*: `FINDEX_SEARCH_OPS`



## winapi::um::minwinbase::FindExSearchMaxSearchOp

*Constant*: `FINDEX_SEARCH_OPS`



## winapi::um::minwinbase::FindExSearchNameMatch

*Constant*: `FINDEX_SEARCH_OPS`



## winapi::um::minwinbase::GET_FILEEX_INFO_LEVELS

*Type Alias*: `u32`



## winapi::um::minwinbase::GetFileExInfoStandard

*Constant*: `GET_FILEEX_INFO_LEVELS`



## winapi::um::minwinbase::GetFileExMaxInfoLevel

*Constant*: `GET_FILEEX_INFO_LEVELS`



## winapi::um::minwinbase::LHND

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_DISCARDABLE

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_DISCARDED

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_FIXED

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_INVALID_HANDLE

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_LOCKCOUNT

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_MODIFY

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_MOVEABLE

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_NOCOMPACT

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_NODISCARD

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_VALID_FLAGS

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LMEM_ZEROINIT

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LOAD_DLL_DEBUG_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::LOAD_DLL_DEBUG_INFO

*Struct*

**Fields:**
- `hFile: um::winnt::HANDLE`
- `lpBaseOfDll: shared::minwindef::LPVOID`
- `dwDebugInfoFileOffset: shared::minwindef::DWORD`
- `nDebugInfoSize: shared::minwindef::DWORD`
- `lpImageName: shared::minwindef::LPVOID`
- `fUnicode: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LOAD_DLL_DEBUG_INFO`



## winapi::um::minwinbase::LOCKFILE_EXCLUSIVE_LOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::LOCKFILE_FAIL_IMMEDIATELY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::LPCONTEXT

*Type Alias*: `um::winnt::PCONTEXT`



## winapi::um::minwinbase::LPCREATE_PROCESS_DEBUG_INFO

*Type Alias*: `*mut CREATE_PROCESS_DEBUG_INFO`



## winapi::um::minwinbase::LPCREATE_THREAD_DEBUG_INFO

*Type Alias*: `*mut CREATE_THREAD_DEBUG_INFO`



## winapi::um::minwinbase::LPCRITICAL_SECTION

*Type Alias*: `um::winnt::PRTL_CRITICAL_SECTION`



## winapi::um::minwinbase::LPCRITICAL_SECTION_DEBUG

*Type Alias*: `um::winnt::PRTL_CRITICAL_SECTION_DEBUG`



## winapi::um::minwinbase::LPDEBUG_EVENT

*Type Alias*: `*mut DEBUG_EVENT`



## winapi::um::minwinbase::LPENCLAVE_ROUTINE

*Type Alias*: `PENCLAVE_ROUTINE`



## winapi::um::minwinbase::LPEXCEPTION_DEBUG_INFO

*Type Alias*: `*mut EXCEPTION_DEBUG_INFO`



## winapi::um::minwinbase::LPEXIT_PROCESS_DEBUG_INFO

*Type Alias*: `*mut EXIT_PROCESS_DEBUG_INFO`



## winapi::um::minwinbase::LPEXIT_THREAD_DEBUG_INFO

*Type Alias*: `*mut EXIT_THREAD_DEBUG_INFO`



## winapi::um::minwinbase::LPLOAD_DLL_DEBUG_INFO

*Type Alias*: `*mut LOAD_DLL_DEBUG_INFO`



## winapi::um::minwinbase::LPOUTPUT_DEBUG_STRING_INFO

*Type Alias*: `*mut OUTPUT_DEBUG_STRING_INFO`



## winapi::um::minwinbase::LPOVERLAPPED

*Type Alias*: `*mut OVERLAPPED`



## winapi::um::minwinbase::LPOVERLAPPED_COMPLETION_ROUTINE

*Type Alias*: `Option<fn(...)>`



## winapi::um::minwinbase::LPOVERLAPPED_ENTRY

*Type Alias*: `*mut OVERLAPPED_ENTRY`



## winapi::um::minwinbase::LPPROCESS_HEAP_ENTRY

*Type Alias*: `*mut PROCESS_HEAP_ENTRY`



## winapi::um::minwinbase::LPRIP_INFO

*Type Alias*: `*mut RIP_INFO`



## winapi::um::minwinbase::LPSECURITY_ATTRIBUTES

*Type Alias*: `*mut SECURITY_ATTRIBUTES`



## winapi::um::minwinbase::LPSYSTEMTIME

*Type Alias*: `*mut SYSTEMTIME`



## winapi::um::minwinbase::LPTHREAD_START_ROUTINE

*Type Alias*: `PTHREAD_START_ROUTINE`



## winapi::um::minwinbase::LPTR

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::LPUNLOAD_DLL_DEBUG_INFO

*Type Alias*: `*mut UNLOAD_DLL_DEBUG_INFO`



## winapi::um::minwinbase::LPWIN32_FIND_DATAA

*Type Alias*: `*mut WIN32_FIND_DATAA`



## winapi::um::minwinbase::LPWIN32_FIND_DATAW

*Type Alias*: `*mut WIN32_FIND_DATAW`



## winapi::um::minwinbase::MaximumFileInfoByHandleClass

*Constant*: `FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::NONZEROLHND

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::NONZEROLPTR

*Constant*: `shared::minwindef::UINT`



## winapi::um::minwinbase::NUMA_NO_PREFERRED_NODE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::OUTPUT_DEBUG_STRING_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::OUTPUT_DEBUG_STRING_INFO

*Struct*

**Fields:**
- `lpDebugStringData: um::winnt::LPSTR`
- `fUnicode: shared::minwindef::WORD`
- `nDebugStringLength: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OUTPUT_DEBUG_STRING_INFO`



## winapi::um::minwinbase::OVERLAPPED

*Struct*

**Fields:**
- `Internal: shared::basetsd::ULONG_PTR`
- `InternalHigh: shared::basetsd::ULONG_PTR`
- `u: OVERLAPPED_u`
- `hEvent: um::winnt::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OVERLAPPED`



## winapi::um::minwinbase::OVERLAPPED_ENTRY

*Struct*

**Fields:**
- `lpCompletionKey: shared::basetsd::ULONG_PTR`
- `lpOverlapped: LPOVERLAPPED`
- `Internal: shared::basetsd::ULONG_PTR`
- `dwNumberOfBytesTransferred: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OVERLAPPED_ENTRY`



## winapi::um::minwinbase::OVERLAPPED_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &OVERLAPPED_u_s`
- `fn s_mut(self: & mut Self) -> & mut OVERLAPPED_u_s`
- `fn Pointer(self: &Self) -> &PVOID`
- `fn Pointer_mut(self: & mut Self) -> & mut PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OVERLAPPED_u`



## winapi::um::minwinbase::OVERLAPPED_u_s

*Struct*

**Fields:**
- `Offset: shared::minwindef::DWORD`
- `OffsetHigh: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OVERLAPPED_u_s`



## winapi::um::minwinbase::PCRITICAL_SECTION

*Type Alias*: `um::winnt::PRTL_CRITICAL_SECTION`



## winapi::um::minwinbase::PCRITICAL_SECTION_DEBUG

*Type Alias*: `um::winnt::PRTL_CRITICAL_SECTION_DEBUG`



## winapi::um::minwinbase::PENCLAVE_ROUTINE

*Type Alias*: `Option<fn(...)>`



## winapi::um::minwinbase::PFILE_INFO_BY_HANDLE_CLASS

*Type Alias*: `*mut FILE_INFO_BY_HANDLE_CLASS`



## winapi::um::minwinbase::PPROCESS_HEAP_ENTRY

*Type Alias*: `*mut PROCESS_HEAP_ENTRY`



## winapi::um::minwinbase::PREASON_CONTEXT

*Type Alias*: `*mut REASON_CONTEXT`



## winapi::um::minwinbase::PROCESS_HEAP_ENTRY

*Struct*

**Fields:**
- `lpData: um::winnt::PVOID`
- `cbData: shared::minwindef::DWORD`
- `cbOverhead: shared::minwindef::BYTE`
- `iRegionIndex: shared::minwindef::BYTE`
- `wFlags: shared::minwindef::WORD`
- `u: PROCESS_HEAP_ENTRY_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HEAP_ENTRY`



## winapi::um::minwinbase::PROCESS_HEAP_ENTRY_BUSY

*Constant*: `shared::minwindef::WORD`



## winapi::um::minwinbase::PROCESS_HEAP_ENTRY_Block

*Struct*

**Fields:**
- `hMem: um::winnt::HANDLE`
- `dwReserved: [shared::minwindef::DWORD; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HEAP_ENTRY_Block`



## winapi::um::minwinbase::PROCESS_HEAP_ENTRY_DDESHARE

*Constant*: `shared::minwindef::WORD`



## winapi::um::minwinbase::PROCESS_HEAP_ENTRY_MOVEABLE

*Constant*: `shared::minwindef::WORD`



## winapi::um::minwinbase::PROCESS_HEAP_ENTRY_Region

*Struct*

**Fields:**
- `dwCommittedSize: shared::minwindef::DWORD`
- `dwUnCommittedSize: shared::minwindef::DWORD`
- `lpFirstBlock: shared::minwindef::LPVOID`
- `lpLastBlock: shared::minwindef::LPVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HEAP_ENTRY_Region`



## winapi::um::minwinbase::PROCESS_HEAP_ENTRY_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Block(self: &Self) -> &PROCESS_HEAP_ENTRY_Block`
- `fn Block_mut(self: & mut Self) -> & mut PROCESS_HEAP_ENTRY_Block`
- `fn Region(self: &Self) -> &PROCESS_HEAP_ENTRY_Region`
- `fn Region_mut(self: & mut Self) -> & mut PROCESS_HEAP_ENTRY_Region`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HEAP_ENTRY_u`



## winapi::um::minwinbase::PROCESS_HEAP_REGION

*Constant*: `shared::minwindef::WORD`



## winapi::um::minwinbase::PROCESS_HEAP_SEG_ALLOC

*Constant*: `shared::minwindef::WORD`



## winapi::um::minwinbase::PROCESS_HEAP_UNCOMMITTED_RANGE

*Constant*: `shared::minwindef::WORD`



## winapi::um::minwinbase::PSECURITY_ATTRIBUTES

*Type Alias*: `*mut SECURITY_ATTRIBUTES`



## winapi::um::minwinbase::PSYSTEMTIME

*Type Alias*: `*mut SYSTEMTIME`



## winapi::um::minwinbase::PTHREAD_START_ROUTINE

*Type Alias*: `Option<fn(...)>`



## winapi::um::minwinbase::PWIN32_FIND_DATAA

*Type Alias*: `*mut WIN32_FIND_DATAA`



## winapi::um::minwinbase::PWIN32_FIND_DATAW

*Type Alias*: `*mut WIN32_FIND_DATAW`



## winapi::um::minwinbase::REASON_CONTEXT

*Struct*

**Fields:**
- `Version: shared::minwindef::ULONG`
- `Flags: shared::minwindef::DWORD`
- `Reason: REASON_CONTEXT_Reason`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REASON_CONTEXT`



## winapi::um::minwinbase::REASON_CONTEXT_Detailed

*Struct*

**Fields:**
- `LocalizedReasonModule: shared::minwindef::HMODULE`
- `LocalizedReasonId: shared::minwindef::ULONG`
- `ReasonStringCount: shared::minwindef::ULONG`
- `ReasonStrings: *mut um::winnt::LPWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REASON_CONTEXT_Detailed`



## winapi::um::minwinbase::REASON_CONTEXT_Reason

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Detailed(self: &Self) -> &REASON_CONTEXT_Detailed`
- `fn Detailed_mut(self: & mut Self) -> & mut REASON_CONTEXT_Detailed`
- `fn SimpleReasonString(self: &Self) -> &LPWSTR`
- `fn SimpleReasonString_mut(self: & mut Self) -> & mut LPWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REASON_CONTEXT_Reason`



## winapi::um::minwinbase::RIP_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::RIP_INFO

*Struct*

**Fields:**
- `dwError: shared::minwindef::DWORD`
- `dwType: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RIP_INFO`



## winapi::um::minwinbase::SECURITY_ATTRIBUTES

*Struct*

**Fields:**
- `nLength: shared::minwindef::DWORD`
- `lpSecurityDescriptor: shared::minwindef::LPVOID`
- `bInheritHandle: shared::minwindef::BOOL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECURITY_ATTRIBUTES`



## winapi::um::minwinbase::STILL_ACTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::SYSTEMTIME

*Struct*

**Fields:**
- `wYear: shared::minwindef::WORD`
- `wMonth: shared::minwindef::WORD`
- `wDayOfWeek: shared::minwindef::WORD`
- `wDay: shared::minwindef::WORD`
- `wHour: shared::minwindef::WORD`
- `wMinute: shared::minwindef::WORD`
- `wSecond: shared::minwindef::WORD`
- `wMilliseconds: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEMTIME`



## winapi::um::minwinbase::UNLOAD_DLL_DEBUG_EVENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::minwinbase::UNLOAD_DLL_DEBUG_INFO

*Struct*

**Fields:**
- `lpBaseOfDll: shared::minwindef::LPVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UNLOAD_DLL_DEBUG_INFO`



## winapi::um::minwinbase::WIN32_FIND_DATAA

*Struct*

**Fields:**
- `dwFileAttributes: shared::minwindef::DWORD`
- `ftCreationTime: shared::minwindef::FILETIME`
- `ftLastAccessTime: shared::minwindef::FILETIME`
- `ftLastWriteTime: shared::minwindef::FILETIME`
- `nFileSizeHigh: shared::minwindef::DWORD`
- `nFileSizeLow: shared::minwindef::DWORD`
- `dwReserved0: shared::minwindef::DWORD`
- `dwReserved1: shared::minwindef::DWORD`
- `cFileName: [um::winnt::CHAR; 260]`
- `cAlternateFileName: [um::winnt::CHAR; 14]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WIN32_FIND_DATAA`



## winapi::um::minwinbase::WIN32_FIND_DATAW

*Struct*

**Fields:**
- `dwFileAttributes: shared::minwindef::DWORD`
- `ftCreationTime: shared::minwindef::FILETIME`
- `ftLastAccessTime: shared::minwindef::FILETIME`
- `ftLastWriteTime: shared::minwindef::FILETIME`
- `nFileSizeHigh: shared::minwindef::DWORD`
- `nFileSizeLow: shared::minwindef::DWORD`
- `dwReserved0: shared::minwindef::DWORD`
- `dwReserved1: shared::minwindef::DWORD`
- `cFileName: [um::winnt::WCHAR; 260]`
- `cAlternateFileName: [um::winnt::WCHAR; 14]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WIN32_FIND_DATAW`



