**ntapi > ntmisc**

# Module: ntmisc

## Contents

**Functions**

- [`NtTraceControl`](#nttracecontrol)
- [`NtTraceEvent`](#nttraceevent)
- [`NtVdmControl`](#ntvdmcontrol)

**Constants**

- [`FLT_PORT_ALL_ACCESS`](#flt_port_all_access)
- [`FLT_PORT_CONNECT`](#flt_port_connect)
- [`VdmAdlibEmulation`](#vdmadlibemulation)
- [`VdmDelayInterrupt`](#vdmdelayinterrupt)
- [`VdmFeatures`](#vdmfeatures)
- [`VdmInitialize`](#vdminitialize)
- [`VdmPMCliControl`](#vdmpmclicontrol)
- [`VdmPrinterDirectIoClose`](#vdmprinterdirectioclose)
- [`VdmPrinterDirectIoOpen`](#vdmprinterdirectioopen)
- [`VdmPrinterInitialize`](#vdmprinterinitialize)
- [`VdmQueryDir`](#vdmquerydir)
- [`VdmQueryVdmProcess`](#vdmqueryvdmprocess)
- [`VdmQueueInterrupt`](#vdmqueueinterrupt)
- [`VdmSetInt21Handler`](#vdmsetint21handler)
- [`VdmSetLdtEntries`](#vdmsetldtentries)
- [`VdmSetProcessLdtInfo`](#vdmsetprocessldtinfo)
- [`VdmStartExecution`](#vdmstartexecution)

**Type Aliases**

- [`PVDMSERVICECLASS`](#pvdmserviceclass)
- [`VDMSERVICECLASS`](#vdmserviceclass)

---

## ntapi::ntmisc::FLT_PORT_ALL_ACCESS

*Constant*: `u32`



## ntapi::ntmisc::FLT_PORT_CONNECT

*Constant*: `u32`



## ntapi::ntmisc::NtTraceControl

*Function*

```rust
fn NtTraceControl(FunctionCode: ULONG, InBuffer: PVOID, InBufferLen: ULONG, OutBuffer: PVOID, OutBufferLen: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntmisc::NtTraceEvent

*Function*

```rust
fn NtTraceEvent(TraceHandle: HANDLE, Flags: ULONG, FieldSize: ULONG, Fields: PVOID) -> NTSTATUS
```



## ntapi::ntmisc::NtVdmControl

*Function*

```rust
fn NtVdmControl(Service: VDMSERVICECLASS, ServiceData: PVOID) -> NTSTATUS
```



## ntapi::ntmisc::PVDMSERVICECLASS

*Type Alias*: `*mut VDMSERVICECLASS`



## ntapi::ntmisc::VDMSERVICECLASS

*Type Alias*: `u32`



## ntapi::ntmisc::VdmAdlibEmulation

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmDelayInterrupt

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmFeatures

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmInitialize

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmPMCliControl

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmPrinterDirectIoClose

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmPrinterDirectIoOpen

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmPrinterInitialize

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmQueryDir

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmQueryVdmProcess

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmQueueInterrupt

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmSetInt21Handler

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmSetLdtEntries

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmSetProcessLdtInfo

*Constant*: `VDMSERVICECLASS`



## ntapi::ntmisc::VdmStartExecution

*Constant*: `VDMSERVICECLASS`



