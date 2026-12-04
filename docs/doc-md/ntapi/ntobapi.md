**ntapi > ntobapi**

# Module: ntobapi

## Contents

**Structs**

- [`OBJECT_BASIC_INFORMATION`](#object_basic_information)
- [`OBJECT_DIRECTORY_INFORMATION`](#object_directory_information)
- [`OBJECT_HANDLE_FLAG_INFORMATION`](#object_handle_flag_information)
- [`OBJECT_NAME_INFORMATION`](#object_name_information)
- [`OBJECT_TYPES_INFORMATION`](#object_types_information)
- [`OBJECT_TYPE_INFORMATION`](#object_type_information)

**Functions**

- [`NtClose`](#ntclose)
- [`NtCompareObjects`](#ntcompareobjects)
- [`NtCreateDirectoryObject`](#ntcreatedirectoryobject)
- [`NtCreateDirectoryObjectEx`](#ntcreatedirectoryobjectex)
- [`NtCreatePrivateNamespace`](#ntcreateprivatenamespace)
- [`NtCreateSymbolicLinkObject`](#ntcreatesymboliclinkobject)
- [`NtDeletePrivateNamespace`](#ntdeleteprivatenamespace)
- [`NtDuplicateObject`](#ntduplicateobject)
- [`NtMakePermanentObject`](#ntmakepermanentobject)
- [`NtMakeTemporaryObject`](#ntmaketemporaryobject)
- [`NtOpenDirectoryObject`](#ntopendirectoryobject)
- [`NtOpenPrivateNamespace`](#ntopenprivatenamespace)
- [`NtOpenSymbolicLinkObject`](#ntopensymboliclinkobject)
- [`NtQueryDirectoryObject`](#ntquerydirectoryobject)
- [`NtQueryObject`](#ntqueryobject)
- [`NtQuerySecurityObject`](#ntquerysecurityobject)
- [`NtQuerySymbolicLinkObject`](#ntquerysymboliclinkobject)
- [`NtSetInformationObject`](#ntsetinformationobject)
- [`NtSetSecurityObject`](#ntsetsecurityobject)
- [`NtSignalAndWaitForSingleObject`](#ntsignalandwaitforsingleobject)
- [`NtWaitForMultipleObjects`](#ntwaitformultipleobjects)
- [`NtWaitForMultipleObjects32`](#ntwaitformultipleobjects32)
- [`NtWaitForSingleObject`](#ntwaitforsingleobject)

**Constants**

- [`DIRECTORY_ALL_ACCESS`](#directory_all_access)
- [`DIRECTORY_CREATE_OBJECT`](#directory_create_object)
- [`DIRECTORY_CREATE_SUBDIRECTORY`](#directory_create_subdirectory)
- [`DIRECTORY_QUERY`](#directory_query)
- [`DIRECTORY_TRAVERSE`](#directory_traverse)
- [`DUPLICATE_CLOSE_SOURCE`](#duplicate_close_source)
- [`DUPLICATE_SAME_ACCESS`](#duplicate_same_access)
- [`DUPLICATE_SAME_ATTRIBUTES`](#duplicate_same_attributes)
- [`MaxObjectInfoClass`](#maxobjectinfoclass)
- [`OBJECT_TYPE_ALL_ACCESS`](#object_type_all_access)
- [`OBJECT_TYPE_CREATE`](#object_type_create)
- [`OBJ_AUDIT_OBJECT_CLOSE`](#obj_audit_object_close)
- [`OBJ_INHERIT`](#obj_inherit)
- [`OBJ_PROTECT_CLOSE`](#obj_protect_close)
- [`ObjectBasicInformation`](#objectbasicinformation)
- [`ObjectHandleFlagInformation`](#objecthandleflaginformation)
- [`ObjectNameInformation`](#objectnameinformation)
- [`ObjectSessionInformation`](#objectsessioninformation)
- [`ObjectSessionObjectInformation`](#objectsessionobjectinformation)
- [`ObjectTypeInformation`](#objecttypeinformation)
- [`ObjectTypesInformation`](#objecttypesinformation)
- [`SYMBOLIC_LINK_ALL_ACCESS`](#symbolic_link_all_access)
- [`SYMBOLIC_LINK_QUERY`](#symbolic_link_query)

**Type Aliases**

- [`OBJECT_INFORMATION_CLASS`](#object_information_class)
- [`POBJECT_BASIC_INFORMATION`](#pobject_basic_information)
- [`POBJECT_DIRECTORY_INFORMATION`](#pobject_directory_information)
- [`POBJECT_HANDLE_FLAG_INFORMATION`](#pobject_handle_flag_information)
- [`POBJECT_NAME_INFORMATION`](#pobject_name_information)
- [`POBJECT_TYPES_INFORMATION`](#pobject_types_information)
- [`POBJECT_TYPE_INFORMATION`](#pobject_type_information)

---

## ntapi::ntobapi::DIRECTORY_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntobapi::DIRECTORY_CREATE_OBJECT

*Constant*: `u32`



## ntapi::ntobapi::DIRECTORY_CREATE_SUBDIRECTORY

*Constant*: `u32`



## ntapi::ntobapi::DIRECTORY_QUERY

*Constant*: `u32`



## ntapi::ntobapi::DIRECTORY_TRAVERSE

*Constant*: `u32`



## ntapi::ntobapi::DUPLICATE_CLOSE_SOURCE

*Constant*: `u32`



## ntapi::ntobapi::DUPLICATE_SAME_ACCESS

*Constant*: `u32`



## ntapi::ntobapi::DUPLICATE_SAME_ATTRIBUTES

*Constant*: `u32`



## ntapi::ntobapi::MaxObjectInfoClass

*Constant*: `OBJECT_INFORMATION_CLASS`



## ntapi::ntobapi::NtClose

*Function*

```rust
fn NtClose(Handle: HANDLE) -> NTSTATUS
```



## ntapi::ntobapi::NtCompareObjects

*Function*

```rust
fn NtCompareObjects(FirstObjectHandle: HANDLE, SecondObjectHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntobapi::NtCreateDirectoryObject

*Function*

```rust
fn NtCreateDirectoryObject(DirectoryHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntobapi::NtCreateDirectoryObjectEx

*Function*

```rust
fn NtCreateDirectoryObjectEx(DirectoryHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ShadowDirectoryHandle: HANDLE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntobapi::NtCreatePrivateNamespace

*Function*

```rust
fn NtCreatePrivateNamespace(NamespaceHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, BoundaryDescriptor: PVOID) -> NTSTATUS
```



## ntapi::ntobapi::NtCreateSymbolicLinkObject

*Function*

```rust
fn NtCreateSymbolicLinkObject(LinkHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, LinkTarget: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntobapi::NtDeletePrivateNamespace

*Function*

```rust
fn NtDeletePrivateNamespace(NamespaceHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntobapi::NtDuplicateObject

*Function*

```rust
fn NtDuplicateObject(SourceProcessHandle: HANDLE, SourceHandle: HANDLE, TargetProcessHandle: HANDLE, TargetHandle: PHANDLE, DesiredAccess: ACCESS_MASK, HandleAttributes: ULONG, Options: ULONG) -> NTSTATUS
```



## ntapi::ntobapi::NtMakePermanentObject

*Function*

```rust
fn NtMakePermanentObject(Handle: HANDLE) -> NTSTATUS
```



## ntapi::ntobapi::NtMakeTemporaryObject

*Function*

```rust
fn NtMakeTemporaryObject(Handle: HANDLE) -> NTSTATUS
```



## ntapi::ntobapi::NtOpenDirectoryObject

*Function*

```rust
fn NtOpenDirectoryObject(DirectoryHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntobapi::NtOpenPrivateNamespace

*Function*

```rust
fn NtOpenPrivateNamespace(NamespaceHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, BoundaryDescriptor: PVOID) -> NTSTATUS
```



## ntapi::ntobapi::NtOpenSymbolicLinkObject

*Function*

```rust
fn NtOpenSymbolicLinkObject(LinkHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntobapi::NtQueryDirectoryObject

*Function*

```rust
fn NtQueryDirectoryObject(DirectoryHandle: HANDLE, Buffer: PVOID, Length: ULONG, ReturnSingleEntry: BOOLEAN, RestartScan: BOOLEAN, Context: PULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntobapi::NtQueryObject

*Function*

```rust
fn NtQueryObject(Handle: HANDLE, ObjectInformationClass: OBJECT_INFORMATION_CLASS, ObjectInformation: PVOID, ObjectInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntobapi::NtQuerySecurityObject

*Function*

```rust
fn NtQuerySecurityObject(Handle: HANDLE, SecurityInformation: SECURITY_INFORMATION, SecurityDescriptor: PSECURITY_DESCRIPTOR, Length: ULONG, LengthNeeded: PULONG) -> NTSTATUS
```



## ntapi::ntobapi::NtQuerySymbolicLinkObject

*Function*

```rust
fn NtQuerySymbolicLinkObject(LinkHandle: HANDLE, LinkTarget: PUNICODE_STRING, ReturnedLength: PULONG) -> NTSTATUS
```



## ntapi::ntobapi::NtSetInformationObject

*Function*

```rust
fn NtSetInformationObject(Handle: HANDLE, ObjectInformationClass: OBJECT_INFORMATION_CLASS, ObjectInformation: PVOID, ObjectInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntobapi::NtSetSecurityObject

*Function*

```rust
fn NtSetSecurityObject(Handle: HANDLE, SecurityInformation: SECURITY_INFORMATION, SecurityDescriptor: PSECURITY_DESCRIPTOR) -> NTSTATUS
```



## ntapi::ntobapi::NtSignalAndWaitForSingleObject

*Function*

```rust
fn NtSignalAndWaitForSingleObject(SignalHandle: HANDLE, WaitHandle: HANDLE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntobapi::NtWaitForMultipleObjects

*Function*

```rust
fn NtWaitForMultipleObjects(Count: ULONG, Handles: *mut HANDLE, WaitType: WAIT_TYPE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntobapi::NtWaitForMultipleObjects32

*Function*

```rust
fn NtWaitForMultipleObjects32(Count: ULONG, Handles: *mut LONG, WaitType: WAIT_TYPE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntobapi::NtWaitForSingleObject

*Function*

```rust
fn NtWaitForSingleObject(Handle: HANDLE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntobapi::OBJECT_BASIC_INFORMATION

*Struct*

**Fields:**
- `Attributes: winapi::shared::ntdef::ULONG`
- `GrantedAccess: winapi::um::winnt::ACCESS_MASK`
- `HandleCount: winapi::shared::ntdef::ULONG`
- `PointerCount: winapi::shared::ntdef::ULONG`
- `PagedPoolCharge: winapi::shared::ntdef::ULONG`
- `NonPagedPoolCharge: winapi::shared::ntdef::ULONG`
- `Reserved: [winapi::shared::ntdef::ULONG; 3]`
- `NameInfoSize: winapi::shared::ntdef::ULONG`
- `TypeInfoSize: winapi::shared::ntdef::ULONG`
- `SecurityDescriptorSize: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_BASIC_INFORMATION`



## ntapi::ntobapi::OBJECT_DIRECTORY_INFORMATION

*Struct*

**Fields:**
- `Name: winapi::shared::ntdef::UNICODE_STRING`
- `TypeName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_DIRECTORY_INFORMATION`



## ntapi::ntobapi::OBJECT_HANDLE_FLAG_INFORMATION

*Struct*

**Fields:**
- `Inherit: winapi::shared::ntdef::BOOLEAN`
- `ProtectFromClose: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_HANDLE_FLAG_INFORMATION`



## ntapi::ntobapi::OBJECT_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntobapi::OBJECT_NAME_INFORMATION

*Struct*

**Fields:**
- `Name: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_NAME_INFORMATION`



## ntapi::ntobapi::OBJECT_TYPES_INFORMATION

*Struct*

**Fields:**
- `NumberOfTypes: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_TYPES_INFORMATION`



## ntapi::ntobapi::OBJECT_TYPE_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntobapi::OBJECT_TYPE_CREATE

*Constant*: `u32`



## ntapi::ntobapi::OBJECT_TYPE_INFORMATION

*Struct*

**Fields:**
- `TypeName: winapi::shared::ntdef::UNICODE_STRING`
- `TotalNumberOfObjects: winapi::shared::ntdef::ULONG`
- `TotalNumberOfHandles: winapi::shared::ntdef::ULONG`
- `TotalPagedPoolUsage: winapi::shared::ntdef::ULONG`
- `TotalNonPagedPoolUsage: winapi::shared::ntdef::ULONG`
- `TotalNamePoolUsage: winapi::shared::ntdef::ULONG`
- `TotalHandleTableUsage: winapi::shared::ntdef::ULONG`
- `HighWaterNumberOfObjects: winapi::shared::ntdef::ULONG`
- `HighWaterNumberOfHandles: winapi::shared::ntdef::ULONG`
- `HighWaterPagedPoolUsage: winapi::shared::ntdef::ULONG`
- `HighWaterNonPagedPoolUsage: winapi::shared::ntdef::ULONG`
- `HighWaterNamePoolUsage: winapi::shared::ntdef::ULONG`
- `HighWaterHandleTableUsage: winapi::shared::ntdef::ULONG`
- `InvalidAttributes: winapi::shared::ntdef::ULONG`
- `GenericMapping: winapi::um::winnt::GENERIC_MAPPING`
- `ValidAccessMask: winapi::shared::ntdef::ULONG`
- `SecurityRequired: winapi::shared::ntdef::BOOLEAN`
- `MaintainHandleCount: winapi::shared::ntdef::BOOLEAN`
- `TypeIndex: winapi::shared::ntdef::UCHAR`
- `ReservedByte: winapi::shared::ntdef::CHAR`
- `PoolType: winapi::shared::ntdef::ULONG`
- `DefaultPagedPoolCharge: winapi::shared::ntdef::ULONG`
- `DefaultNonPagedPoolCharge: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_TYPE_INFORMATION`



## ntapi::ntobapi::OBJ_AUDIT_OBJECT_CLOSE

*Constant*: `u32`



## ntapi::ntobapi::OBJ_INHERIT

*Constant*: `u32`



## ntapi::ntobapi::OBJ_PROTECT_CLOSE

*Constant*: `u32`



## ntapi::ntobapi::ObjectBasicInformation

*Constant*: `OBJECT_INFORMATION_CLASS`



## ntapi::ntobapi::ObjectHandleFlagInformation

*Constant*: `OBJECT_INFORMATION_CLASS`



## ntapi::ntobapi::ObjectNameInformation

*Constant*: `OBJECT_INFORMATION_CLASS`



## ntapi::ntobapi::ObjectSessionInformation

*Constant*: `OBJECT_INFORMATION_CLASS`



## ntapi::ntobapi::ObjectSessionObjectInformation

*Constant*: `OBJECT_INFORMATION_CLASS`



## ntapi::ntobapi::ObjectTypeInformation

*Constant*: `OBJECT_INFORMATION_CLASS`



## ntapi::ntobapi::ObjectTypesInformation

*Constant*: `OBJECT_INFORMATION_CLASS`



## ntapi::ntobapi::POBJECT_BASIC_INFORMATION

*Type Alias*: `*mut OBJECT_BASIC_INFORMATION`



## ntapi::ntobapi::POBJECT_DIRECTORY_INFORMATION

*Type Alias*: `*mut OBJECT_DIRECTORY_INFORMATION`



## ntapi::ntobapi::POBJECT_HANDLE_FLAG_INFORMATION

*Type Alias*: `*mut OBJECT_HANDLE_FLAG_INFORMATION`



## ntapi::ntobapi::POBJECT_NAME_INFORMATION

*Type Alias*: `*mut OBJECT_NAME_INFORMATION`



## ntapi::ntobapi::POBJECT_TYPES_INFORMATION

*Type Alias*: `*mut OBJECT_TYPES_INFORMATION`



## ntapi::ntobapi::POBJECT_TYPE_INFORMATION

*Type Alias*: `*mut OBJECT_TYPE_INFORMATION`



## ntapi::ntobapi::SYMBOLIC_LINK_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntobapi::SYMBOLIC_LINK_QUERY

*Constant*: `u32`



