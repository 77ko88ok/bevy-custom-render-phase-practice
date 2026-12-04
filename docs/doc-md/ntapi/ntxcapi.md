**ntapi > ntxcapi**

# Module: ntxcapi

## Contents

**Functions**

- [`NtContinue`](#ntcontinue)
- [`NtRaiseException`](#ntraiseexception)
- [`RtlAssert`](#rtlassert)
- [`RtlDispatchException`](#rtldispatchexception)
- [`RtlRaiseException`](#rtlraiseexception)
- [`RtlRaiseStatus`](#rtlraisestatus)

---

## ntapi::ntxcapi::NtContinue

*Function*

```rust
fn NtContinue(ContextRecord: PCONTEXT, TestAlert: BOOLEAN) -> NTSTATUS
```



## ntapi::ntxcapi::NtRaiseException

*Function*

```rust
fn NtRaiseException(ExceptionRecord: PEXCEPTION_RECORD, ContextRecord: PCONTEXT, FirstChance: BOOLEAN) -> NTSTATUS
```



## ntapi::ntxcapi::RtlAssert

*Function*

```rust
fn RtlAssert(VoidFailedAssertion: PVOID, VoidFileName: PVOID, LineNumber: ULONG, MutableMessage: PSTR)
```



## ntapi::ntxcapi::RtlDispatchException

*Function*

```rust
fn RtlDispatchException(ExceptionRecord: PEXCEPTION_RECORD, ContextRecord: PCONTEXT) -> BOOLEAN
```



## ntapi::ntxcapi::RtlRaiseException

*Function*

```rust
fn RtlRaiseException(ExceptionRecord: PEXCEPTION_RECORD)
```



## ntapi::ntxcapi::RtlRaiseStatus

*Function*

```rust
fn RtlRaiseStatus(Status: NTSTATUS)
```



