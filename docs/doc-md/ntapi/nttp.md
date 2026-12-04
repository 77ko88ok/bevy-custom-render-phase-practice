**ntapi > nttp**

# Module: nttp

## Contents

**Structs**

- [`TP_ALPC`](#tp_alpc)

**Functions**

- [`TpAllocAlpcCompletion`](#tpallocalpccompletion)
- [`TpAllocAlpcCompletionEx`](#tpallocalpccompletionex)
- [`TpAllocCleanupGroup`](#tpalloccleanupgroup)
- [`TpAllocIoCompletion`](#tpallociocompletion)
- [`TpAllocPool`](#tpallocpool)
- [`TpAllocTimer`](#tpalloctimer)
- [`TpAllocWait`](#tpallocwait)
- [`TpAllocWork`](#tpallocwork)
- [`TpCallbackLeaveCriticalSectionOnCompletion`](#tpcallbackleavecriticalsectiononcompletion)
- [`TpCallbackMayRunLong`](#tpcallbackmayrunlong)
- [`TpCallbackReleaseMutexOnCompletion`](#tpcallbackreleasemutexoncompletion)
- [`TpCallbackReleaseSemaphoreOnCompletion`](#tpcallbackreleasesemaphoreoncompletion)
- [`TpCallbackSetEventOnCompletion`](#tpcallbackseteventoncompletion)
- [`TpCallbackUnloadDllOnCompletion`](#tpcallbackunloaddlloncompletion)
- [`TpCancelAsyncIoOperation`](#tpcancelasynciooperation)
- [`TpCaptureCaller`](#tpcapturecaller)
- [`TpCheckTerminateWorker`](#tpcheckterminateworker)
- [`TpDisassociateCallback`](#tpdisassociatecallback)
- [`TpIsTimerSet`](#tpistimerset)
- [`TpPostWork`](#tppostwork)
- [`TpQueryPoolStackInformation`](#tpquerypoolstackinformation)
- [`TpReleaseAlpcCompletion`](#tpreleasealpccompletion)
- [`TpReleaseCleanupGroup`](#tpreleasecleanupgroup)
- [`TpReleaseCleanupGroupMembers`](#tpreleasecleanupgroupmembers)
- [`TpReleaseIoCompletion`](#tpreleaseiocompletion)
- [`TpReleasePool`](#tpreleasepool)
- [`TpReleaseTimer`](#tpreleasetimer)
- [`TpReleaseWait`](#tpreleasewait)
- [`TpReleaseWork`](#tpreleasework)
- [`TpSetPoolMaxThreads`](#tpsetpoolmaxthreads)
- [`TpSetPoolMinThreads`](#tpsetpoolminthreads)
- [`TpSetPoolStackInformation`](#tpsetpoolstackinformation)
- [`TpSetTimer`](#tpsettimer)
- [`TpSetWait`](#tpsetwait)
- [`TpSimpleTryPost`](#tpsimpletrypost)
- [`TpStartAsyncIoOperation`](#tpstartasynciooperation)
- [`TpWaitForAlpcCompletion`](#tpwaitforalpccompletion)
- [`TpWaitForIoCompletion`](#tpwaitforiocompletion)
- [`TpWaitForTimer`](#tpwaitfortimer)
- [`TpWaitForWait`](#tpwaitforwait)
- [`TpWaitForWork`](#tpwaitforwork)

**Constants**

- [`MaxTpTraceType`](#maxtptracetype)
- [`TpTraceThreadAffinity`](#tptracethreadaffinity)
- [`TpTraceThreadPriority`](#tptracethreadpriority)

**Type Aliases**

- [`PTP_ALPC`](#ptp_alpc)
- [`PTP_ALPC_CALLBACK`](#ptp_alpc_callback)
- [`PTP_ALPC_CALLBACK_EX`](#ptp_alpc_callback_ex)
- [`PTP_IO_CALLBACK`](#ptp_io_callback)
- [`TP_TRACE_TYPE`](#tp_trace_type)

---

## ntapi::nttp::MaxTpTraceType

*Constant*: `TP_TRACE_TYPE`



## ntapi::nttp::PTP_ALPC

*Type Alias*: `*mut TP_ALPC`



## ntapi::nttp::PTP_ALPC_CALLBACK

*Type Alias*: `Option<fn(...)>`



## ntapi::nttp::PTP_ALPC_CALLBACK_EX

*Type Alias*: `Option<fn(...)>`



## ntapi::nttp::PTP_IO_CALLBACK

*Type Alias*: `Option<fn(...)>`



## ntapi::nttp::TP_ALPC

*Struct*

**Tuple Struct**: `()`



## ntapi::nttp::TP_TRACE_TYPE

*Type Alias*: `u32`



## ntapi::nttp::TpAllocAlpcCompletion

*Function*

```rust
fn TpAllocAlpcCompletion(AlpcReturn: *mut PTP_ALPC, AlpcPort: HANDLE, Callback: PTP_ALPC_CALLBACK, Context: PVOID, CallbackEnviron: PTP_CALLBACK_ENVIRON) -> NTSTATUS
```



## ntapi::nttp::TpAllocAlpcCompletionEx

*Function*

```rust
fn TpAllocAlpcCompletionEx(AlpcReturn: *mut PTP_ALPC, AlpcPort: HANDLE, Callback: PTP_ALPC_CALLBACK_EX, Context: PVOID, CallbackEnviron: PTP_CALLBACK_ENVIRON) -> NTSTATUS
```



## ntapi::nttp::TpAllocCleanupGroup

*Function*

```rust
fn TpAllocCleanupGroup(CleanupGroupReturn: *mut PTP_CLEANUP_GROUP) -> NTSTATUS
```



## ntapi::nttp::TpAllocIoCompletion

*Function*

```rust
fn TpAllocIoCompletion(IoReturn: *mut PTP_IO, File: HANDLE, Callback: PTP_IO_CALLBACK, Context: PVOID, CallbackEnviron: PTP_CALLBACK_ENVIRON) -> NTSTATUS
```



## ntapi::nttp::TpAllocPool

*Function*

```rust
fn TpAllocPool(PoolReturn: *mut PTP_POOL, Reserved: PVOID) -> NTSTATUS
```



## ntapi::nttp::TpAllocTimer

*Function*

```rust
fn TpAllocTimer(Timer: *mut PTP_TIMER, Callback: PTP_TIMER_CALLBACK, Context: PVOID, CallbackEnviron: PTP_CALLBACK_ENVIRON) -> NTSTATUS
```



## ntapi::nttp::TpAllocWait

*Function*

```rust
fn TpAllocWait(WaitReturn: *mut PTP_WAIT, Callback: PTP_WAIT_CALLBACK, Context: PVOID, CallbackEnviron: PTP_CALLBACK_ENVIRON) -> NTSTATUS
```



## ntapi::nttp::TpAllocWork

*Function*

```rust
fn TpAllocWork(WorkReturn: *mut PTP_WORK, Callback: PTP_WORK_CALLBACK, Context: PVOID, CallbackEnviron: PTP_CALLBACK_ENVIRON) -> NTSTATUS
```



## ntapi::nttp::TpCallbackLeaveCriticalSectionOnCompletion

*Function*

```rust
fn TpCallbackLeaveCriticalSectionOnCompletion(Instance: PTP_CALLBACK_INSTANCE, CriticalSection: PRTL_CRITICAL_SECTION)
```



## ntapi::nttp::TpCallbackMayRunLong

*Function*

```rust
fn TpCallbackMayRunLong(Instance: PTP_CALLBACK_INSTANCE) -> NTSTATUS
```



## ntapi::nttp::TpCallbackReleaseMutexOnCompletion

*Function*

```rust
fn TpCallbackReleaseMutexOnCompletion(Instance: PTP_CALLBACK_INSTANCE, Mutex: HANDLE)
```



## ntapi::nttp::TpCallbackReleaseSemaphoreOnCompletion

*Function*

```rust
fn TpCallbackReleaseSemaphoreOnCompletion(Instance: PTP_CALLBACK_INSTANCE, Semaphore: HANDLE, ReleaseCount: LONG)
```



## ntapi::nttp::TpCallbackSetEventOnCompletion

*Function*

```rust
fn TpCallbackSetEventOnCompletion(Instance: PTP_CALLBACK_INSTANCE, Event: HANDLE)
```



## ntapi::nttp::TpCallbackUnloadDllOnCompletion

*Function*

```rust
fn TpCallbackUnloadDllOnCompletion(Instance: PTP_CALLBACK_INSTANCE, DllHandle: PVOID)
```



## ntapi::nttp::TpCancelAsyncIoOperation

*Function*

```rust
fn TpCancelAsyncIoOperation(Io: PTP_IO)
```



## ntapi::nttp::TpCaptureCaller

*Function*

```rust
fn TpCaptureCaller(Type: TP_TRACE_TYPE)
```



## ntapi::nttp::TpCheckTerminateWorker

*Function*

```rust
fn TpCheckTerminateWorker(Thread: HANDLE)
```



## ntapi::nttp::TpDisassociateCallback

*Function*

```rust
fn TpDisassociateCallback(Instance: PTP_CALLBACK_INSTANCE)
```



## ntapi::nttp::TpIsTimerSet

*Function*

```rust
fn TpIsTimerSet(Timer: PTP_TIMER) -> LOGICAL
```



## ntapi::nttp::TpPostWork

*Function*

```rust
fn TpPostWork(Work: PTP_WORK)
```



## ntapi::nttp::TpQueryPoolStackInformation

*Function*

```rust
fn TpQueryPoolStackInformation(Pool: PTP_POOL, PoolStackInformation: PTP_POOL_STACK_INFORMATION) -> NTSTATUS
```



## ntapi::nttp::TpReleaseAlpcCompletion

*Function*

```rust
fn TpReleaseAlpcCompletion(Alpc: PTP_ALPC)
```



## ntapi::nttp::TpReleaseCleanupGroup

*Function*

```rust
fn TpReleaseCleanupGroup(CleanupGroup: PTP_CLEANUP_GROUP)
```



## ntapi::nttp::TpReleaseCleanupGroupMembers

*Function*

```rust
fn TpReleaseCleanupGroupMembers(CleanupGroup: PTP_CLEANUP_GROUP, CancelPendingCallbacks: LOGICAL, CleanupParameter: PVOID)
```



## ntapi::nttp::TpReleaseIoCompletion

*Function*

```rust
fn TpReleaseIoCompletion(Io: PTP_IO)
```



## ntapi::nttp::TpReleasePool

*Function*

```rust
fn TpReleasePool(Pool: PTP_POOL)
```



## ntapi::nttp::TpReleaseTimer

*Function*

```rust
fn TpReleaseTimer(Timer: PTP_TIMER)
```



## ntapi::nttp::TpReleaseWait

*Function*

```rust
fn TpReleaseWait(Wait: PTP_WAIT)
```



## ntapi::nttp::TpReleaseWork

*Function*

```rust
fn TpReleaseWork(Work: PTP_WORK)
```



## ntapi::nttp::TpSetPoolMaxThreads

*Function*

```rust
fn TpSetPoolMaxThreads(Pool: PTP_POOL, MaxThreads: LONG)
```



## ntapi::nttp::TpSetPoolMinThreads

*Function*

```rust
fn TpSetPoolMinThreads(Pool: PTP_POOL, MinThreads: LONG) -> NTSTATUS
```



## ntapi::nttp::TpSetPoolStackInformation

*Function*

```rust
fn TpSetPoolStackInformation(Pool: PTP_POOL, PoolStackInformation: PTP_POOL_STACK_INFORMATION) -> NTSTATUS
```



## ntapi::nttp::TpSetTimer

*Function*

```rust
fn TpSetTimer(Timer: PTP_TIMER, DueTime: PLARGE_INTEGER, Period: LONG, WindowLength: LONG)
```



## ntapi::nttp::TpSetWait

*Function*

```rust
fn TpSetWait(Wait: PTP_WAIT, Handle: HANDLE, Timeout: PLARGE_INTEGER)
```



## ntapi::nttp::TpSimpleTryPost

*Function*

```rust
fn TpSimpleTryPost(Callback: PTP_SIMPLE_CALLBACK, Context: PVOID, CallbackEnviron: PTP_CALLBACK_ENVIRON) -> NTSTATUS
```



## ntapi::nttp::TpStartAsyncIoOperation

*Function*

```rust
fn TpStartAsyncIoOperation(Io: PTP_IO)
```



## ntapi::nttp::TpTraceThreadAffinity

*Constant*: `TP_TRACE_TYPE`



## ntapi::nttp::TpTraceThreadPriority

*Constant*: `TP_TRACE_TYPE`



## ntapi::nttp::TpWaitForAlpcCompletion

*Function*

```rust
fn TpWaitForAlpcCompletion(Alpc: PTP_ALPC)
```



## ntapi::nttp::TpWaitForIoCompletion

*Function*

```rust
fn TpWaitForIoCompletion(Io: PTP_IO, CancelPendingCallbacks: LOGICAL)
```



## ntapi::nttp::TpWaitForTimer

*Function*

```rust
fn TpWaitForTimer(Timer: PTP_TIMER, CancelPendingCallbacks: LOGICAL)
```



## ntapi::nttp::TpWaitForWait

*Function*

```rust
fn TpWaitForWait(Wait: PTP_WAIT, CancelPendingCallbacks: LOGICAL)
```



## ntapi::nttp::TpWaitForWork

*Function*

```rust
fn TpWaitForWork(Work: PTP_WORK, CancelPendingCallbacks: LOGICAL)
```



