**ntapi > ntkeapi**

# Module: ntkeapi

## Contents

**Functions**

- [`NtCallbackReturn`](#ntcallbackreturn)
- [`NtFlushProcessWriteBuffers`](#ntflushprocesswritebuffers)
- [`NtQueryDebugFilterState`](#ntquerydebugfilterstate)
- [`NtSetDebugFilterState`](#ntsetdebugfilterstate)
- [`NtYieldExecution`](#ntyieldexecution)

**Constants**

- [`DeferredReady`](#deferredready)
- [`DelayExecution`](#delayexecution)
- [`Executive`](#executive)
- [`FreePage`](#freepage)
- [`GateWaitObsolete`](#gatewaitobsolete)
- [`HIGH_PRIORITY`](#high_priority)
- [`Initialized`](#initialized)
- [`KHeteroCpuPolicyAll`](#kheterocpupolicyall)
- [`KHeteroCpuPolicyBiasedLarge`](#kheterocpupolicybiasedlarge)
- [`KHeteroCpuPolicyBiasedSmall`](#kheterocpupolicybiasedsmall)
- [`KHeteroCpuPolicyDefault`](#kheterocpupolicydefault)
- [`KHeteroCpuPolicyDynamic`](#kheterocpupolicydynamic)
- [`KHeteroCpuPolicyLarge`](#kheterocpupolicylarge)
- [`KHeteroCpuPolicyLargeOrIdle`](#kheterocpupolicylargeoridle)
- [`KHeteroCpuPolicyMax`](#kheterocpupolicymax)
- [`KHeteroCpuPolicySmall`](#kheterocpupolicysmall)
- [`KHeteroCpuPolicySmallOrIdle`](#kheterocpupolicysmalloridle)
- [`KHeteroCpuPolicyStaticMax`](#kheterocpupolicystaticmax)
- [`LOW_PRIORITY`](#low_priority)
- [`LOW_REALTIME_PRIORITY`](#low_realtime_priority)
- [`MAXIMUM_PRIORITY`](#maximum_priority)
- [`MaximumThreadState`](#maximumthreadstate)
- [`MaximumWaitReason`](#maximumwaitreason)
- [`PageIn`](#pagein)
- [`PoolAllocation`](#poolallocation)
- [`Profile2Issue`](#profile2issue)
- [`Profile3Issue`](#profile3issue)
- [`Profile4Issue`](#profile4issue)
- [`ProfileAlignmentFixup`](#profilealignmentfixup)
- [`ProfileBranchInstructions`](#profilebranchinstructions)
- [`ProfileBranchMispredictions`](#profilebranchmispredictions)
- [`ProfileCacheMisses`](#profilecachemisses)
- [`ProfileDcacheAccesses`](#profiledcacheaccesses)
- [`ProfileDcacheMisses`](#profiledcachemisses)
- [`ProfileFpInstructions`](#profilefpinstructions)
- [`ProfileIcacheIssues`](#profileicacheissues)
- [`ProfileIcacheMisses`](#profileicachemisses)
- [`ProfileIntegerInstructions`](#profileintegerinstructions)
- [`ProfileLoadInstructions`](#profileloadinstructions)
- [`ProfileLoadLinkedIssues`](#profileloadlinkedissues)
- [`ProfileMaximum`](#profilemaximum)
- [`ProfileMemoryBarrierCycles`](#profilememorybarriercycles)
- [`ProfilePipelineDry`](#profilepipelinedry)
- [`ProfilePipelineFrozen`](#profilepipelinefrozen)
- [`ProfileSpecialInstructions`](#profilespecialinstructions)
- [`ProfileStoreInstructions`](#profilestoreinstructions)
- [`ProfileTime`](#profiletime)
- [`ProfileTotalCycles`](#profiletotalcycles)
- [`ProfileTotalIssues`](#profiletotalissues)
- [`ProfileTotalNonissues`](#profiletotalnonissues)
- [`Ready`](#ready)
- [`Running`](#running)
- [`Standby`](#standby)
- [`Suspended`](#suspended)
- [`Terminated`](#terminated)
- [`Transition`](#transition)
- [`UserRequest`](#userrequest)
- [`Waiting`](#waiting)
- [`WaitingForProcessInSwap`](#waitingforprocessinswap)
- [`WrAlertByThreadId`](#wralertbythreadid)
- [`WrCalloutStack`](#wrcalloutstack)
- [`WrCpuRateControl`](#wrcpuratecontrol)
- [`WrDeferredPreempt`](#wrdeferredpreempt)
- [`WrDelayExecution`](#wrdelayexecution)
- [`WrDispatchInt`](#wrdispatchint)
- [`WrEventPair`](#wreventpair)
- [`WrExecutive`](#wrexecutive)
- [`WrFastMutex`](#wrfastmutex)
- [`WrFreePage`](#wrfreepage)
- [`WrGuardedMutex`](#wrguardedmutex)
- [`WrKernel`](#wrkernel)
- [`WrKeyedEvent`](#wrkeyedevent)
- [`WrLpcReceive`](#wrlpcreceive)
- [`WrLpcReply`](#wrlpcreply)
- [`WrMutex`](#wrmutex)
- [`WrPageIn`](#wrpagein)
- [`WrPageOut`](#wrpageout)
- [`WrPoolAllocation`](#wrpoolallocation)
- [`WrPreempted`](#wrpreempted)
- [`WrProcessInSwap`](#wrprocessinswap)
- [`WrPushLock`](#wrpushlock)
- [`WrQuantumEnd`](#wrquantumend)
- [`WrQueue`](#wrqueue)
- [`WrRendezvous`](#wrrendezvous)
- [`WrResource`](#wrresource)
- [`WrRundown`](#wrrundown)
- [`WrSuspended`](#wrsuspended)
- [`WrTerminated`](#wrterminated)
- [`WrUserRequest`](#wruserrequest)
- [`WrVirtualMemory`](#wrvirtualmemory)
- [`WrYieldExecution`](#wryieldexecution)

**Type Aliases**

- [`KHETERO_CPU_POLICY`](#khetero_cpu_policy)
- [`KPROFILE_SOURCE`](#kprofile_source)
- [`KTHREAD_STATE`](#kthread_state)
- [`KWAIT_REASON`](#kwait_reason)
- [`PKHETERO_CPU_POLICY`](#pkhetero_cpu_policy)
- [`PKTHREAD_STATE`](#pkthread_state)
- [`PKWAIT_REASON`](#pkwait_reason)

---

## ntapi::ntkeapi::DeferredReady

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::DelayExecution

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::Executive

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::FreePage

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::GateWaitObsolete

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::HIGH_PRIORITY

*Constant*: `u32`



## ntapi::ntkeapi::Initialized

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::KHETERO_CPU_POLICY

*Type Alias*: `u32`



## ntapi::ntkeapi::KHeteroCpuPolicyAll

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicyBiasedLarge

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicyBiasedSmall

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicyDefault

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicyDynamic

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicyLarge

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicyLargeOrIdle

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicyMax

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicySmall

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicySmallOrIdle

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KHeteroCpuPolicyStaticMax

*Constant*: `KHETERO_CPU_POLICY`



## ntapi::ntkeapi::KPROFILE_SOURCE

*Type Alias*: `u32`



## ntapi::ntkeapi::KTHREAD_STATE

*Type Alias*: `u32`



## ntapi::ntkeapi::KWAIT_REASON

*Type Alias*: `u32`



## ntapi::ntkeapi::LOW_PRIORITY

*Constant*: `u32`



## ntapi::ntkeapi::LOW_REALTIME_PRIORITY

*Constant*: `u32`



## ntapi::ntkeapi::MAXIMUM_PRIORITY

*Constant*: `u32`



## ntapi::ntkeapi::MaximumThreadState

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::MaximumWaitReason

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::NtCallbackReturn

*Function*

```rust
fn NtCallbackReturn(OutputBuffer: PVOID, OutputLength: ULONG, Status: NTSTATUS) -> NTSTATUS
```



## ntapi::ntkeapi::NtFlushProcessWriteBuffers

*Function*

```rust
fn NtFlushProcessWriteBuffers()
```



## ntapi::ntkeapi::NtQueryDebugFilterState

*Function*

```rust
fn NtQueryDebugFilterState(ComponentId: ULONG, Level: ULONG) -> NTSTATUS
```



## ntapi::ntkeapi::NtSetDebugFilterState

*Function*

```rust
fn NtSetDebugFilterState(ComponentId: ULONG, Level: ULONG, State: BOOLEAN) -> NTSTATUS
```



## ntapi::ntkeapi::NtYieldExecution

*Function*

```rust
fn NtYieldExecution() -> NTSTATUS
```



## ntapi::ntkeapi::PKHETERO_CPU_POLICY

*Type Alias*: `*mut KHETERO_CPU_POLICY`



## ntapi::ntkeapi::PKTHREAD_STATE

*Type Alias*: `*mut KTHREAD_STATE`



## ntapi::ntkeapi::PKWAIT_REASON

*Type Alias*: `*mut KWAIT_REASON`



## ntapi::ntkeapi::PageIn

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::PoolAllocation

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::Profile2Issue

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::Profile3Issue

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::Profile4Issue

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileAlignmentFixup

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileBranchInstructions

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileBranchMispredictions

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileCacheMisses

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileDcacheAccesses

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileDcacheMisses

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileFpInstructions

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileIcacheIssues

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileIcacheMisses

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileIntegerInstructions

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileLoadInstructions

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileLoadLinkedIssues

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileMaximum

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileMemoryBarrierCycles

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfilePipelineDry

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfilePipelineFrozen

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileSpecialInstructions

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileStoreInstructions

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileTime

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileTotalCycles

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileTotalIssues

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::ProfileTotalNonissues

*Constant*: `KPROFILE_SOURCE`



## ntapi::ntkeapi::Ready

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::Running

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::Standby

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::Suspended

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::Terminated

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::Transition

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::UserRequest

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::Waiting

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::WaitingForProcessInSwap

*Constant*: `KTHREAD_STATE`



## ntapi::ntkeapi::WrAlertByThreadId

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrCalloutStack

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrCpuRateControl

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrDeferredPreempt

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrDelayExecution

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrDispatchInt

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrEventPair

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrExecutive

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrFastMutex

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrFreePage

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrGuardedMutex

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrKernel

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrKeyedEvent

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrLpcReceive

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrLpcReply

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrMutex

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrPageIn

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrPageOut

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrPoolAllocation

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrPreempted

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrProcessInSwap

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrPushLock

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrQuantumEnd

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrQueue

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrRendezvous

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrResource

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrRundown

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrSuspended

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrTerminated

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrUserRequest

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrVirtualMemory

*Constant*: `KWAIT_REASON`



## ntapi::ntkeapi::WrYieldExecution

*Constant*: `KWAIT_REASON`



