**ntapi > ntsmss**

# Module: ntsmss

## Contents

**Functions**

- [`RtlConnectToSm`](#rtlconnecttosm)
- [`RtlSendMsgToSm`](#rtlsendmsgtosm)

---

## ntapi::ntsmss::RtlConnectToSm

*Function*

```rust
fn RtlConnectToSm(ApiPortName: PUNICODE_STRING, ApiPortHandle: HANDLE, ProcessImageType: DWORD, SmssConnection: PHANDLE) -> NTSTATUS
```



## ntapi::ntsmss::RtlSendMsgToSm

*Function*

```rust
fn RtlSendMsgToSm(ApiPortHandle: HANDLE, MessageData: PPORT_MESSAGE) -> NTSTATUS
```



