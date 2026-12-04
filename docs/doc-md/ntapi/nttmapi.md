**ntapi > nttmapi**

# Module: nttmapi

## Contents

**Functions**

- [`NtCommitComplete`](#ntcommitcomplete)
- [`NtCommitEnlistment`](#ntcommitenlistment)
- [`NtCommitTransaction`](#ntcommittransaction)
- [`NtCreateEnlistment`](#ntcreateenlistment)
- [`NtCreateResourceManager`](#ntcreateresourcemanager)
- [`NtCreateTransaction`](#ntcreatetransaction)
- [`NtCreateTransactionManager`](#ntcreatetransactionmanager)
- [`NtEnumerateTransactionObject`](#ntenumeratetransactionobject)
- [`NtFreezeTransactions`](#ntfreezetransactions)
- [`NtGetNotificationResourceManager`](#ntgetnotificationresourcemanager)
- [`NtOpenEnlistment`](#ntopenenlistment)
- [`NtOpenResourceManager`](#ntopenresourcemanager)
- [`NtOpenTransaction`](#ntopentransaction)
- [`NtOpenTransactionManager`](#ntopentransactionmanager)
- [`NtPrePrepareComplete`](#ntprepreparecomplete)
- [`NtPrePrepareEnlistment`](#ntpreprepareenlistment)
- [`NtPrepareComplete`](#ntpreparecomplete)
- [`NtPrepareEnlistment`](#ntprepareenlistment)
- [`NtPropagationComplete`](#ntpropagationcomplete)
- [`NtPropagationFailed`](#ntpropagationfailed)
- [`NtQueryInformationEnlistment`](#ntqueryinformationenlistment)
- [`NtQueryInformationResourceManager`](#ntqueryinformationresourcemanager)
- [`NtQueryInformationTransaction`](#ntqueryinformationtransaction)
- [`NtQueryInformationTransactionManager`](#ntqueryinformationtransactionmanager)
- [`NtReadOnlyEnlistment`](#ntreadonlyenlistment)
- [`NtRecoverEnlistment`](#ntrecoverenlistment)
- [`NtRecoverResourceManager`](#ntrecoverresourcemanager)
- [`NtRecoverTransactionManager`](#ntrecovertransactionmanager)
- [`NtRegisterProtocolAddressInformation`](#ntregisterprotocoladdressinformation)
- [`NtRenameTransactionManager`](#ntrenametransactionmanager)
- [`NtRollbackComplete`](#ntrollbackcomplete)
- [`NtRollbackEnlistment`](#ntrollbackenlistment)
- [`NtRollbackTransaction`](#ntrollbacktransaction)
- [`NtRollforwardTransactionManager`](#ntrollforwardtransactionmanager)
- [`NtSetInformationEnlistment`](#ntsetinformationenlistment)
- [`NtSetInformationResourceManager`](#ntsetinformationresourcemanager)
- [`NtSetInformationTransaction`](#ntsetinformationtransaction)
- [`NtSetInformationTransactionManager`](#ntsetinformationtransactionmanager)
- [`NtSinglePhaseReject`](#ntsinglephasereject)
- [`NtThawTransactions`](#ntthawtransactions)

---

## ntapi::nttmapi::NtCommitComplete

*Function*

```rust
fn NtCommitComplete(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtCommitEnlistment

*Function*

```rust
fn NtCommitEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtCommitTransaction

*Function*

```rust
fn NtCommitTransaction(TransactionHandle: HANDLE, Wait: BOOLEAN) -> NTSTATUS
```



## ntapi::nttmapi::NtCreateEnlistment

*Function*

```rust
fn NtCreateEnlistment(EnlistmentHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ResourceManagerHandle: HANDLE, TransactionHandle: HANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, NotificationMask: NOTIFICATION_MASK, EnlistmentKey: PVOID) -> NTSTATUS
```



## ntapi::nttmapi::NtCreateResourceManager

*Function*

```rust
fn NtCreateResourceManager(ResourceManagerHandle: PHANDLE, DesiredAccess: ACCESS_MASK, TmHandle: HANDLE, RmGuid: LPGUID, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, Description: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::nttmapi::NtCreateTransaction

*Function*

```rust
fn NtCreateTransaction(TransactionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Uow: LPGUID, TmHandle: HANDLE, CreateOptions: ULONG, IsolationLevel: ULONG, IsolationFlags: ULONG, Timeout: PLARGE_INTEGER, Description: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::nttmapi::NtCreateTransactionManager

*Function*

```rust
fn NtCreateTransactionManager(TmHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, LogFileName: PUNICODE_STRING, CreateOptions: ULONG, CommitStrength: ULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtEnumerateTransactionObject

*Function*

```rust
fn NtEnumerateTransactionObject(RootObjectHandle: HANDLE, QueryType: KTMOBJECT_TYPE, ObjectCursor: PKTMOBJECT_CURSOR, ObjectCursorLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtFreezeTransactions

*Function*

```rust
fn NtFreezeTransactions(FreezeTimeout: PLARGE_INTEGER, ThawTimeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtGetNotificationResourceManager

*Function*

```rust
fn NtGetNotificationResourceManager(ResourceManagerHandle: HANDLE, TransactionNotification: PTRANSACTION_NOTIFICATION, NotificationLength: ULONG, Timeout: PLARGE_INTEGER, ReturnLength: PULONG, Asynchronous: ULONG, AsynchronousContext: ULONG_PTR) -> NTSTATUS
```



## ntapi::nttmapi::NtOpenEnlistment

*Function*

```rust
fn NtOpenEnlistment(EnlistmentHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ResourceManagerHandle: HANDLE, EnlistmentGuid: LPGUID, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::nttmapi::NtOpenResourceManager

*Function*

```rust
fn NtOpenResourceManager(ResourceManagerHandle: PHANDLE, DesiredAccess: ACCESS_MASK, TmHandle: HANDLE, ResourceManagerGuid: LPGUID, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::nttmapi::NtOpenTransaction

*Function*

```rust
fn NtOpenTransaction(TransactionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Uow: LPGUID, TmHandle: HANDLE) -> NTSTATUS
```



## ntapi::nttmapi::NtOpenTransactionManager

*Function*

```rust
fn NtOpenTransactionManager(TmHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, LogFileName: PUNICODE_STRING, TmIdentity: LPGUID, OpenOptions: ULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtPrePrepareComplete

*Function*

```rust
fn NtPrePrepareComplete(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtPrePrepareEnlistment

*Function*

```rust
fn NtPrePrepareEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtPrepareComplete

*Function*

```rust
fn NtPrepareComplete(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtPrepareEnlistment

*Function*

```rust
fn NtPrepareEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtPropagationComplete

*Function*

```rust
fn NtPropagationComplete(ResourceManagerHandle: HANDLE, RequestCookie: ULONG, BufferLength: ULONG, Buffer: PVOID) -> NTSTATUS
```



## ntapi::nttmapi::NtPropagationFailed

*Function*

```rust
fn NtPropagationFailed(ResourceManagerHandle: HANDLE, RequestCookie: ULONG, PropStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::nttmapi::NtQueryInformationEnlistment

*Function*

```rust
fn NtQueryInformationEnlistment(EnlistmentHandle: HANDLE, EnlistmentInformationClass: ENLISTMENT_INFORMATION_CLASS, EnlistmentInformation: PVOID, EnlistmentInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtQueryInformationResourceManager

*Function*

```rust
fn NtQueryInformationResourceManager(ResourceManagerHandle: HANDLE, ResourceManagerInformationClass: RESOURCEMANAGER_INFORMATION_CLASS, ResourceManagerInformation: PVOID, ResourceManagerInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtQueryInformationTransaction

*Function*

```rust
fn NtQueryInformationTransaction(TransactionHandle: HANDLE, TransactionInformationClass: TRANSACTION_INFORMATION_CLASS, TransactionInformation: PVOID, TransactionInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtQueryInformationTransactionManager

*Function*

```rust
fn NtQueryInformationTransactionManager(TransactionManagerHandle: HANDLE, TransactionManagerInformationClass: TRANSACTIONMANAGER_INFORMATION_CLASS, TransactionManagerInformation: PVOID, TransactionManagerInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtReadOnlyEnlistment

*Function*

```rust
fn NtReadOnlyEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtRecoverEnlistment

*Function*

```rust
fn NtRecoverEnlistment(EnlistmentHandle: HANDLE, EnlistmentKey: PVOID) -> NTSTATUS
```



## ntapi::nttmapi::NtRecoverResourceManager

*Function*

```rust
fn NtRecoverResourceManager(ResourceManagerHandle: HANDLE) -> NTSTATUS
```



## ntapi::nttmapi::NtRecoverTransactionManager

*Function*

```rust
fn NtRecoverTransactionManager(TransactionManagerHandle: HANDLE) -> NTSTATUS
```



## ntapi::nttmapi::NtRegisterProtocolAddressInformation

*Function*

```rust
fn NtRegisterProtocolAddressInformation(ResourceManager: HANDLE, ProtocolId: PCRM_PROTOCOL_ID, ProtocolInformationSize: ULONG, ProtocolInformation: PVOID, CreateOptions: ULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtRenameTransactionManager

*Function*

```rust
fn NtRenameTransactionManager(LogFileName: PUNICODE_STRING, ExistingTransactionManagerGuid: LPGUID) -> NTSTATUS
```



## ntapi::nttmapi::NtRollbackComplete

*Function*

```rust
fn NtRollbackComplete(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtRollbackEnlistment

*Function*

```rust
fn NtRollbackEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtRollbackTransaction

*Function*

```rust
fn NtRollbackTransaction(TransactionHandle: HANDLE, Wait: BOOLEAN) -> NTSTATUS
```



## ntapi::nttmapi::NtRollforwardTransactionManager

*Function*

```rust
fn NtRollforwardTransactionManager(TransactionManagerHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtSetInformationEnlistment

*Function*

```rust
fn NtSetInformationEnlistment(EnlistmentHandle: HANDLE, EnlistmentInformationClass: ENLISTMENT_INFORMATION_CLASS, EnlistmentInformation: PVOID, EnlistmentInformationLength: ULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtSetInformationResourceManager

*Function*

```rust
fn NtSetInformationResourceManager(ResourceManagerHandle: HANDLE, ResourceManagerInformationClass: RESOURCEMANAGER_INFORMATION_CLASS, ResourceManagerInformation: PVOID, ResourceManagerInformationLength: ULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtSetInformationTransaction

*Function*

```rust
fn NtSetInformationTransaction(TransactionHandle: HANDLE, TransactionInformationClass: TRANSACTION_INFORMATION_CLASS, TransactionInformation: PVOID, TransactionInformationLength: ULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtSetInformationTransactionManager

*Function*

```rust
fn NtSetInformationTransactionManager(TmHandle: HANDLE, TransactionManagerInformationClass: TRANSACTIONMANAGER_INFORMATION_CLASS, TransactionManagerInformation: PVOID, TransactionManagerInformationLength: ULONG) -> NTSTATUS
```



## ntapi::nttmapi::NtSinglePhaseReject

*Function*

```rust
fn NtSinglePhaseReject(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::nttmapi::NtThawTransactions

*Function*

```rust
fn NtThawTransactions() -> NTSTATUS
```



