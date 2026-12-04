**ntapi > ntregapi**

# Module: ntregapi

## Contents

**Structs**

- [`KEY_BASIC_INFORMATION`](#key_basic_information)
- [`KEY_CACHED_INFORMATION`](#key_cached_information)
- [`KEY_CONTROL_FLAGS_INFORMATION`](#key_control_flags_information)
- [`KEY_FLAGS_INFORMATION`](#key_flags_information)
- [`KEY_FULL_INFORMATION`](#key_full_information)
- [`KEY_HANDLE_TAGS_INFORMATION`](#key_handle_tags_information)
- [`KEY_LAYER_INFORMATION`](#key_layer_information)
- [`KEY_NAME_INFORMATION`](#key_name_information)
- [`KEY_NODE_INFORMATION`](#key_node_information)
- [`KEY_OPEN_SUBKEYS_INFORMATION`](#key_open_subkeys_information)
- [`KEY_PID_ARRAY`](#key_pid_array)
- [`KEY_SET_LAYER_INFORMATION`](#key_set_layer_information)
- [`KEY_SET_VIRTUALIZATION_INFORMATION`](#key_set_virtualization_information)
- [`KEY_TRUST_INFORMATION`](#key_trust_information)
- [`KEY_VALUE_BASIC_INFORMATION`](#key_value_basic_information)
- [`KEY_VALUE_ENTRY`](#key_value_entry)
- [`KEY_VALUE_FULL_INFORMATION`](#key_value_full_information)
- [`KEY_VALUE_LAYER_INFORMATION`](#key_value_layer_information)
- [`KEY_VALUE_PARTIAL_INFORMATION`](#key_value_partial_information)
- [`KEY_VALUE_PARTIAL_INFORMATION_ALIGN64`](#key_value_partial_information_align64)
- [`KEY_VIRTUALIZATION_INFORMATION`](#key_virtualization_information)
- [`KEY_WOW64_FLAGS_INFORMATION`](#key_wow64_flags_information)
- [`KEY_WRITE_TIME_INFORMATION`](#key_write_time_information)
- [`REG_NOTIFY_INFORMATION`](#reg_notify_information)

**Functions**

- [`NtCompactKeys`](#ntcompactkeys)
- [`NtCompressKey`](#ntcompresskey)
- [`NtCreateKey`](#ntcreatekey)
- [`NtCreateKeyTransacted`](#ntcreatekeytransacted)
- [`NtDeleteKey`](#ntdeletekey)
- [`NtDeleteValueKey`](#ntdeletevaluekey)
- [`NtEnumerateKey`](#ntenumeratekey)
- [`NtEnumerateValueKey`](#ntenumeratevaluekey)
- [`NtFlushKey`](#ntflushkey)
- [`NtFreezeRegistry`](#ntfreezeregistry)
- [`NtInitializeRegistry`](#ntinitializeregistry)
- [`NtLoadKey`](#ntloadkey)
- [`NtLoadKey2`](#ntloadkey2)
- [`NtLoadKeyEx`](#ntloadkeyex)
- [`NtLockProductActivationKeys`](#ntlockproductactivationkeys)
- [`NtLockRegistryKey`](#ntlockregistrykey)
- [`NtNotifyChangeKey`](#ntnotifychangekey)
- [`NtNotifyChangeMultipleKeys`](#ntnotifychangemultiplekeys)
- [`NtOpenKey`](#ntopenkey)
- [`NtOpenKeyEx`](#ntopenkeyex)
- [`NtOpenKeyTransacted`](#ntopenkeytransacted)
- [`NtOpenKeyTransactedEx`](#ntopenkeytransactedex)
- [`NtQueryKey`](#ntquerykey)
- [`NtQueryMultipleValueKey`](#ntquerymultiplevaluekey)
- [`NtQueryOpenSubKeys`](#ntqueryopensubkeys)
- [`NtQueryOpenSubKeysEx`](#ntqueryopensubkeysex)
- [`NtQueryValueKey`](#ntqueryvaluekey)
- [`NtRenameKey`](#ntrenamekey)
- [`NtReplaceKey`](#ntreplacekey)
- [`NtRestoreKey`](#ntrestorekey)
- [`NtSaveKey`](#ntsavekey)
- [`NtSaveKeyEx`](#ntsavekeyex)
- [`NtSaveMergedKeys`](#ntsavemergedkeys)
- [`NtSetInformationKey`](#ntsetinformationkey)
- [`NtSetValueKey`](#ntsetvaluekey)
- [`NtThawRegistry`](#ntthawregistry)
- [`NtUnloadKey`](#ntunloadkey)
- [`NtUnloadKey2`](#ntunloadkey2)
- [`NtUnloadKeyEx`](#ntunloadkeyex)

**Constants**

- [`KeyAdded`](#keyadded)
- [`KeyBasicInformation`](#keybasicinformation)
- [`KeyCachedInformation`](#keycachedinformation)
- [`KeyControlFlagsInformation`](#keycontrolflagsinformation)
- [`KeyFlagsInformation`](#keyflagsinformation)
- [`KeyFullInformation`](#keyfullinformation)
- [`KeyHandleTagsInformation`](#keyhandletagsinformation)
- [`KeyLayerInformation`](#keylayerinformation)
- [`KeyModified`](#keymodified)
- [`KeyNameInformation`](#keynameinformation)
- [`KeyNodeInformation`](#keynodeinformation)
- [`KeyRemoved`](#keyremoved)
- [`KeySetDebugInformation`](#keysetdebuginformation)
- [`KeySetHandleTagsInformation`](#keysethandletagsinformation)
- [`KeySetLayerInformation`](#keysetlayerinformation)
- [`KeySetVirtualizationInformation`](#keysetvirtualizationinformation)
- [`KeyTrustInformation`](#keytrustinformation)
- [`KeyValueBasicInformation`](#keyvaluebasicinformation)
- [`KeyValueFullInformation`](#keyvaluefullinformation)
- [`KeyValueFullInformationAlign64`](#keyvaluefullinformationalign64)
- [`KeyValueLayerInformation`](#keyvaluelayerinformation)
- [`KeyValuePartialInformation`](#keyvaluepartialinformation)
- [`KeyValuePartialInformationAlign64`](#keyvaluepartialinformationalign64)
- [`KeyVirtualizationInformation`](#keyvirtualizationinformation)
- [`KeyWow64FlagsInformation`](#keywow64flagsinformation)
- [`KeyWriteTimeInformation`](#keywritetimeinformation)
- [`MaxKeyInfoClass`](#maxkeyinfoclass)
- [`MaxKeySetInfoClass`](#maxkeysetinfoclass)
- [`MaxKeyValueInfoClass`](#maxkeyvalueinfoclass)
- [`REG_FORCE_UNLOAD`](#reg_force_unload)
- [`REG_INIT_BOOT_ACCEPTED_BASE`](#reg_init_boot_accepted_base)
- [`REG_INIT_BOOT_ACCEPTED_MAX`](#reg_init_boot_accepted_max)
- [`REG_INIT_BOOT_SETUP`](#reg_init_boot_setup)
- [`REG_INIT_BOOT_SM`](#reg_init_boot_sm)
- [`REG_MAX_KEY_NAME_LENGTH`](#reg_max_key_name_length)
- [`REG_MAX_KEY_VALUE_NAME_LENGTH`](#reg_max_key_value_name_length)
- [`REG_UNLOAD_LEGAL_FLAGS`](#reg_unload_legal_flags)

**Type Aliases**

- [`KEY_INFORMATION_CLASS`](#key_information_class)
- [`KEY_SET_INFORMATION_CLASS`](#key_set_information_class)
- [`KEY_VALUE_INFORMATION_CLASS`](#key_value_information_class)
- [`PKEY_BASIC_INFORMATION`](#pkey_basic_information)
- [`PKEY_CACHED_INFORMATION`](#pkey_cached_information)
- [`PKEY_CONTROL_FLAGS_INFORMATION`](#pkey_control_flags_information)
- [`PKEY_FLAGS_INFORMATION`](#pkey_flags_information)
- [`PKEY_FULL_INFORMATION`](#pkey_full_information)
- [`PKEY_HANDLE_TAGS_INFORMATION`](#pkey_handle_tags_information)
- [`PKEY_LAYER_INFORMATION`](#pkey_layer_information)
- [`PKEY_NAME_INFORMATION`](#pkey_name_information)
- [`PKEY_NODE_INFORMATION`](#pkey_node_information)
- [`PKEY_OPEN_SUBKEYS_INFORMATION`](#pkey_open_subkeys_information)
- [`PKEY_PID_ARRAY`](#pkey_pid_array)
- [`PKEY_SET_LAYER_INFORMATION`](#pkey_set_layer_information)
- [`PKEY_SET_VIRTUALIZATION_INFORMATION`](#pkey_set_virtualization_information)
- [`PKEY_TRUST_INFORMATION`](#pkey_trust_information)
- [`PKEY_VALUE_BASIC_INFORMATION`](#pkey_value_basic_information)
- [`PKEY_VALUE_ENTRY`](#pkey_value_entry)
- [`PKEY_VALUE_FULL_INFORMATION`](#pkey_value_full_information)
- [`PKEY_VALUE_LAYER_INFORMATION`](#pkey_value_layer_information)
- [`PKEY_VALUE_PARTIAL_INFORMATION`](#pkey_value_partial_information)
- [`PKEY_VALUE_PARTIAL_INFORMATION_ALIGN64`](#pkey_value_partial_information_align64)
- [`PKEY_VIRTUALIZATION_INFORMATION`](#pkey_virtualization_information)
- [`PKEY_WOW64_FLAGS_INFORMATION`](#pkey_wow64_flags_information)
- [`PKEY_WRITE_TIME_INFORMATION`](#pkey_write_time_information)
- [`PREG_NOTIFY_INFORMATION`](#preg_notify_information)
- [`REG_ACTION`](#reg_action)

---

## ntapi::ntregapi::KEY_BASIC_INFORMATION

*Struct*

**Fields:**
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `TitleIndex: winapi::shared::ntdef::ULONG`
- `NameLength: winapi::shared::ntdef::ULONG`
- `Name: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_BASIC_INFORMATION`



## ntapi::ntregapi::KEY_CACHED_INFORMATION

*Struct*

**Fields:**
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `TitleIndex: winapi::shared::ntdef::ULONG`
- `SubKeys: winapi::shared::ntdef::ULONG`
- `MaxNameLen: winapi::shared::ntdef::ULONG`
- `Values: winapi::shared::ntdef::ULONG`
- `MaxValueNameLen: winapi::shared::ntdef::ULONG`
- `MaxValueDataLen: winapi::shared::ntdef::ULONG`
- `NameLength: winapi::shared::ntdef::ULONG`
- `Name: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_CACHED_INFORMATION`



## ntapi::ntregapi::KEY_CONTROL_FLAGS_INFORMATION

*Struct*

**Fields:**
- `ControlFlags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_CONTROL_FLAGS_INFORMATION`



## ntapi::ntregapi::KEY_FLAGS_INFORMATION

*Struct*

**Fields:**
- `UserFlags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_FLAGS_INFORMATION`



## ntapi::ntregapi::KEY_FULL_INFORMATION

*Struct*

**Fields:**
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `TitleIndex: winapi::shared::ntdef::ULONG`
- `ClassOffset: winapi::shared::ntdef::ULONG`
- `ClassLength: winapi::shared::ntdef::ULONG`
- `SubKeys: winapi::shared::ntdef::ULONG`
- `MaxNameLen: winapi::shared::ntdef::ULONG`
- `MaxClassLen: winapi::shared::ntdef::ULONG`
- `Values: winapi::shared::ntdef::ULONG`
- `MaxValueNameLen: winapi::shared::ntdef::ULONG`
- `MaxValueDataLen: winapi::shared::ntdef::ULONG`
- `Class: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_FULL_INFORMATION`



## ntapi::ntregapi::KEY_HANDLE_TAGS_INFORMATION

*Struct*

**Fields:**
- `HandleTags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_HANDLE_TAGS_INFORMATION`



## ntapi::ntregapi::KEY_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntregapi::KEY_LAYER_INFORMATION

*Struct*

**Fields:**
- `IsTombstone: winapi::shared::ntdef::ULONG`
- `IsSupersedeLocal: winapi::shared::ntdef::ULONG`
- `IsSupersedeTree: winapi::shared::ntdef::ULONG`
- `ClassIsInherited: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_LAYER_INFORMATION`



## ntapi::ntregapi::KEY_NAME_INFORMATION

*Struct*

**Fields:**
- `NameLength: winapi::shared::ntdef::ULONG`
- `Name: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_NAME_INFORMATION`



## ntapi::ntregapi::KEY_NODE_INFORMATION

*Struct*

**Fields:**
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `TitleIndex: winapi::shared::ntdef::ULONG`
- `ClassOffset: winapi::shared::ntdef::ULONG`
- `ClassLength: winapi::shared::ntdef::ULONG`
- `NameLength: winapi::shared::ntdef::ULONG`
- `Name: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_NODE_INFORMATION`



## ntapi::ntregapi::KEY_OPEN_SUBKEYS_INFORMATION

*Struct*

**Fields:**
- `Count: winapi::shared::ntdef::ULONG`
- `KeyArray: [KEY_PID_ARRAY; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_OPEN_SUBKEYS_INFORMATION`



## ntapi::ntregapi::KEY_PID_ARRAY

*Struct*

**Fields:**
- `PID: winapi::shared::ntdef::HANDLE`
- `KeyName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_PID_ARRAY`



## ntapi::ntregapi::KEY_SET_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntregapi::KEY_SET_LAYER_INFORMATION

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn IsTombstone(self: &Self) -> ULONG`
- `fn set_IsTombstone(self: & mut Self, val: ULONG)`
- `fn IsSupersedeLocal(self: &Self) -> ULONG`
- `fn set_IsSupersedeLocal(self: & mut Self, val: ULONG)`
- `fn IsSupersedeTree(self: &Self) -> ULONG`
- `fn set_IsSupersedeTree(self: & mut Self, val: ULONG)`
- `fn ClassIsInherited(self: &Self) -> ULONG`
- `fn set_ClassIsInherited(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_SET_LAYER_INFORMATION`



## ntapi::ntregapi::KEY_SET_VIRTUALIZATION_INFORMATION

*Struct*

**Fields:**
- `HandleTags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn VirtualTarget(self: &Self) -> ULONG`
- `fn set_VirtualTarget(self: & mut Self, val: ULONG)`
- `fn VirtualStore(self: &Self) -> ULONG`
- `fn set_VirtualStore(self: & mut Self, val: ULONG)`
- `fn VirtualSource(self: &Self) -> ULONG`
- `fn set_VirtualSource(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_SET_VIRTUALIZATION_INFORMATION`



## ntapi::ntregapi::KEY_TRUST_INFORMATION

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn TrustedKey(self: &Self) -> ULONG`
- `fn set_TrustedKey(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_TRUST_INFORMATION`



## ntapi::ntregapi::KEY_VALUE_BASIC_INFORMATION

*Struct*

**Fields:**
- `TitleIndex: winapi::shared::ntdef::ULONG`
- `Type: winapi::shared::ntdef::ULONG`
- `NameLength: winapi::shared::ntdef::ULONG`
- `Name: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_VALUE_BASIC_INFORMATION`



## ntapi::ntregapi::KEY_VALUE_ENTRY

*Struct*

**Fields:**
- `ValueName: winapi::shared::ntdef::PUNICODE_STRING`
- `DataLength: winapi::shared::ntdef::ULONG`
- `DataOffset: winapi::shared::ntdef::ULONG`
- `Type: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_VALUE_ENTRY`



## ntapi::ntregapi::KEY_VALUE_FULL_INFORMATION

*Struct*

**Fields:**
- `TitleIndex: winapi::shared::ntdef::ULONG`
- `Type: winapi::shared::ntdef::ULONG`
- `DataOffset: winapi::shared::ntdef::ULONG`
- `DataLength: winapi::shared::ntdef::ULONG`
- `NameLength: winapi::shared::ntdef::ULONG`
- `Name: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_VALUE_FULL_INFORMATION`



## ntapi::ntregapi::KEY_VALUE_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntregapi::KEY_VALUE_LAYER_INFORMATION

*Struct*

**Fields:**
- `IsTombstone: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_VALUE_LAYER_INFORMATION`



## ntapi::ntregapi::KEY_VALUE_PARTIAL_INFORMATION

*Struct*

**Fields:**
- `TitleIndex: winapi::shared::ntdef::ULONG`
- `Type: winapi::shared::ntdef::ULONG`
- `DataLength: winapi::shared::ntdef::ULONG`
- `Data: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_VALUE_PARTIAL_INFORMATION`



## ntapi::ntregapi::KEY_VALUE_PARTIAL_INFORMATION_ALIGN64

*Struct*

**Fields:**
- `Type: winapi::shared::ntdef::ULONG`
- `DataLength: winapi::shared::ntdef::ULONG`
- `Data: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_VALUE_PARTIAL_INFORMATION_ALIGN64`



## ntapi::ntregapi::KEY_VIRTUALIZATION_INFORMATION

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn VirtualizationCandidate(self: &Self) -> ULONG`
- `fn set_VirtualizationCandidate(self: & mut Self, val: ULONG)`
- `fn VirtualizationEnabled(self: &Self) -> ULONG`
- `fn set_VirtualizationEnabled(self: & mut Self, val: ULONG)`
- `fn VirtualTarget(self: &Self) -> ULONG`
- `fn set_VirtualTarget(self: & mut Self, val: ULONG)`
- `fn VirtualStore(self: &Self) -> ULONG`
- `fn set_VirtualStore(self: & mut Self, val: ULONG)`
- `fn VirtualSource(self: &Self) -> ULONG`
- `fn set_VirtualSource(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_VIRTUALIZATION_INFORMATION`



## ntapi::ntregapi::KEY_WOW64_FLAGS_INFORMATION

*Struct*

**Fields:**
- `UserFlags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_WOW64_FLAGS_INFORMATION`



## ntapi::ntregapi::KEY_WRITE_TIME_INFORMATION

*Struct*

**Fields:**
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KEY_WRITE_TIME_INFORMATION`



## ntapi::ntregapi::KeyAdded

*Constant*: `REG_ACTION`



## ntapi::ntregapi::KeyBasicInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyCachedInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyControlFlagsInformation

*Constant*: `KEY_SET_INFORMATION_CLASS`



## ntapi::ntregapi::KeyFlagsInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyFullInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyHandleTagsInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyLayerInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyModified

*Constant*: `REG_ACTION`



## ntapi::ntregapi::KeyNameInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyNodeInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyRemoved

*Constant*: `REG_ACTION`



## ntapi::ntregapi::KeySetDebugInformation

*Constant*: `KEY_SET_INFORMATION_CLASS`



## ntapi::ntregapi::KeySetHandleTagsInformation

*Constant*: `KEY_SET_INFORMATION_CLASS`



## ntapi::ntregapi::KeySetLayerInformation

*Constant*: `KEY_SET_INFORMATION_CLASS`



## ntapi::ntregapi::KeySetVirtualizationInformation

*Constant*: `KEY_SET_INFORMATION_CLASS`



## ntapi::ntregapi::KeyTrustInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyValueBasicInformation

*Constant*: `KEY_VALUE_INFORMATION_CLASS`



## ntapi::ntregapi::KeyValueFullInformation

*Constant*: `KEY_VALUE_INFORMATION_CLASS`



## ntapi::ntregapi::KeyValueFullInformationAlign64

*Constant*: `KEY_VALUE_INFORMATION_CLASS`



## ntapi::ntregapi::KeyValueLayerInformation

*Constant*: `KEY_VALUE_INFORMATION_CLASS`



## ntapi::ntregapi::KeyValuePartialInformation

*Constant*: `KEY_VALUE_INFORMATION_CLASS`



## ntapi::ntregapi::KeyValuePartialInformationAlign64

*Constant*: `KEY_VALUE_INFORMATION_CLASS`



## ntapi::ntregapi::KeyVirtualizationInformation

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::KeyWow64FlagsInformation

*Constant*: `KEY_SET_INFORMATION_CLASS`



## ntapi::ntregapi::KeyWriteTimeInformation

*Constant*: `KEY_SET_INFORMATION_CLASS`



## ntapi::ntregapi::MaxKeyInfoClass

*Constant*: `KEY_INFORMATION_CLASS`



## ntapi::ntregapi::MaxKeySetInfoClass

*Constant*: `KEY_SET_INFORMATION_CLASS`



## ntapi::ntregapi::MaxKeyValueInfoClass

*Constant*: `KEY_VALUE_INFORMATION_CLASS`



## ntapi::ntregapi::NtCompactKeys

*Function*

```rust
fn NtCompactKeys(Count: ULONG, KeyArray: *mut HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtCompressKey

*Function*

```rust
fn NtCompressKey(Key: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtCreateKey

*Function*

```rust
fn NtCreateKey(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TitleIndex: ULONG, Class: PUNICODE_STRING, CreateOptions: ULONG, Disposition: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtCreateKeyTransacted

*Function*

```rust
fn NtCreateKeyTransacted(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TitleIndex: ULONG, Class: PUNICODE_STRING, CreateOptions: ULONG, TransactionHandle: HANDLE, Disposition: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtDeleteKey

*Function*

```rust
fn NtDeleteKey(KeyHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtDeleteValueKey

*Function*

```rust
fn NtDeleteValueKey(KeyHandle: HANDLE, ValueName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntregapi::NtEnumerateKey

*Function*

```rust
fn NtEnumerateKey(KeyHandle: HANDLE, Index: ULONG, KeyInformationClass: KEY_INFORMATION_CLASS, KeyInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtEnumerateValueKey

*Function*

```rust
fn NtEnumerateValueKey(KeyHandle: HANDLE, Index: ULONG, KeyValueInformationClass: KEY_VALUE_INFORMATION_CLASS, KeyValueInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtFlushKey

*Function*

```rust
fn NtFlushKey(KeyHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtFreezeRegistry

*Function*

```rust
fn NtFreezeRegistry(TimeOutInSeconds: ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtInitializeRegistry

*Function*

```rust
fn NtInitializeRegistry(BootCondition: USHORT) -> NTSTATUS
```



## ntapi::ntregapi::NtLoadKey

*Function*

```rust
fn NtLoadKey(TargetKey: POBJECT_ATTRIBUTES, SourceFile: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntregapi::NtLoadKey2

*Function*

```rust
fn NtLoadKey2(TargetKey: POBJECT_ATTRIBUTES, SourceFile: POBJECT_ATTRIBUTES, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtLoadKeyEx

*Function*

```rust
fn NtLoadKeyEx(TargetKey: POBJECT_ATTRIBUTES, SourceFile: POBJECT_ATTRIBUTES, Flags: ULONG, TrustClassKey: HANDLE, Event: HANDLE, DesiredAccess: ACCESS_MASK, RootHandle: PHANDLE, IoStatus: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntregapi::NtLockProductActivationKeys

*Function*

```rust
fn NtLockProductActivationKeys(pPrivateVer: *mut ULONG, pSafeMode: *mut ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtLockRegistryKey

*Function*

```rust
fn NtLockRegistryKey(KeyHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtNotifyChangeKey

*Function*

```rust
fn NtNotifyChangeKey(KeyHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, CompletionFilter: ULONG, WatchTree: BOOLEAN, Buffer: PVOID, BufferSize: ULONG, Asynchronous: BOOLEAN) -> NTSTATUS
```



## ntapi::ntregapi::NtNotifyChangeMultipleKeys

*Function*

```rust
fn NtNotifyChangeMultipleKeys(MasterKeyHandle: HANDLE, Count: ULONG, SubordinateObjects: *mut OBJECT_ATTRIBUTES, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, CompletionFilter: ULONG, WatchTree: BOOLEAN, Buffer: PVOID, BufferSize: ULONG, Asynchronous: BOOLEAN) -> NTSTATUS
```



## ntapi::ntregapi::NtOpenKey

*Function*

```rust
fn NtOpenKey(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntregapi::NtOpenKeyEx

*Function*

```rust
fn NtOpenKeyEx(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, OpenOptions: ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtOpenKeyTransacted

*Function*

```rust
fn NtOpenKeyTransacted(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TransactionHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtOpenKeyTransactedEx

*Function*

```rust
fn NtOpenKeyTransactedEx(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, OpenOptions: ULONG, TransactionHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtQueryKey

*Function*

```rust
fn NtQueryKey(KeyHandle: HANDLE, KeyInformationClass: KEY_INFORMATION_CLASS, KeyInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtQueryMultipleValueKey

*Function*

```rust
fn NtQueryMultipleValueKey(KeyHandle: HANDLE, ValueEntries: PKEY_VALUE_ENTRY, EntryCount: ULONG, ValueBuffer: PVOID, BufferLength: PULONG, RequiredBufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtQueryOpenSubKeys

*Function*

```rust
fn NtQueryOpenSubKeys(TargetKey: POBJECT_ATTRIBUTES, HandleCount: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtQueryOpenSubKeysEx

*Function*

```rust
fn NtQueryOpenSubKeysEx(TargetKey: POBJECT_ATTRIBUTES, BufferLength: ULONG, Buffer: PVOID, RequiredSize: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtQueryValueKey

*Function*

```rust
fn NtQueryValueKey(KeyHandle: HANDLE, ValueName: PUNICODE_STRING, KeyValueInformationClass: KEY_VALUE_INFORMATION_CLASS, KeyValueInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtRenameKey

*Function*

```rust
fn NtRenameKey(KeyHandle: HANDLE, NewName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntregapi::NtReplaceKey

*Function*

```rust
fn NtReplaceKey(NewFile: POBJECT_ATTRIBUTES, TargetHandle: HANDLE, OldFile: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntregapi::NtRestoreKey

*Function*

```rust
fn NtRestoreKey(KeyHandle: HANDLE, FileHandle: HANDLE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtSaveKey

*Function*

```rust
fn NtSaveKey(KeyHandle: HANDLE, FileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtSaveKeyEx

*Function*

```rust
fn NtSaveKeyEx(KeyHandle: HANDLE, FileHandle: HANDLE, Format: ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtSaveMergedKeys

*Function*

```rust
fn NtSaveMergedKeys(HighPrecedenceKeyHandle: HANDLE, LowPrecedenceKeyHandle: HANDLE, FileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::NtSetInformationKey

*Function*

```rust
fn NtSetInformationKey(KeyHandle: HANDLE, KeySetInformationClass: KEY_SET_INFORMATION_CLASS, KeySetInformation: PVOID, KeySetInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtSetValueKey

*Function*

```rust
fn NtSetValueKey(KeyHandle: HANDLE, ValueName: PUNICODE_STRING, TitleIndex: ULONG, Type: ULONG, Data: PVOID, DataSize: ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtThawRegistry

*Function*

```rust
fn NtThawRegistry() -> NTSTATUS
```



## ntapi::ntregapi::NtUnloadKey

*Function*

```rust
fn NtUnloadKey(TargetKey: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntregapi::NtUnloadKey2

*Function*

```rust
fn NtUnloadKey2(TargetKey: POBJECT_ATTRIBUTES, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntregapi::NtUnloadKeyEx

*Function*

```rust
fn NtUnloadKeyEx(TargetKey: POBJECT_ATTRIBUTES, Event: HANDLE) -> NTSTATUS
```



## ntapi::ntregapi::PKEY_BASIC_INFORMATION

*Type Alias*: `*mut KEY_BASIC_INFORMATION`



## ntapi::ntregapi::PKEY_CACHED_INFORMATION

*Type Alias*: `*mut KEY_CACHED_INFORMATION`



## ntapi::ntregapi::PKEY_CONTROL_FLAGS_INFORMATION

*Type Alias*: `*mut KEY_CONTROL_FLAGS_INFORMATION`



## ntapi::ntregapi::PKEY_FLAGS_INFORMATION

*Type Alias*: `*mut KEY_FLAGS_INFORMATION`



## ntapi::ntregapi::PKEY_FULL_INFORMATION

*Type Alias*: `*mut KEY_FULL_INFORMATION`



## ntapi::ntregapi::PKEY_HANDLE_TAGS_INFORMATION

*Type Alias*: `*mut KEY_HANDLE_TAGS_INFORMATION`



## ntapi::ntregapi::PKEY_LAYER_INFORMATION

*Type Alias*: `*mut KEY_LAYER_INFORMATION`



## ntapi::ntregapi::PKEY_NAME_INFORMATION

*Type Alias*: `*mut KEY_NAME_INFORMATION`



## ntapi::ntregapi::PKEY_NODE_INFORMATION

*Type Alias*: `*mut KEY_NODE_INFORMATION`



## ntapi::ntregapi::PKEY_OPEN_SUBKEYS_INFORMATION

*Type Alias*: `*mut KEY_OPEN_SUBKEYS_INFORMATION`



## ntapi::ntregapi::PKEY_PID_ARRAY

*Type Alias*: `*mut KEY_PID_ARRAY`



## ntapi::ntregapi::PKEY_SET_LAYER_INFORMATION

*Type Alias*: `*mut KEY_SET_LAYER_INFORMATION`



## ntapi::ntregapi::PKEY_SET_VIRTUALIZATION_INFORMATION

*Type Alias*: `*mut KEY_SET_VIRTUALIZATION_INFORMATION`



## ntapi::ntregapi::PKEY_TRUST_INFORMATION

*Type Alias*: `*mut KEY_TRUST_INFORMATION`



## ntapi::ntregapi::PKEY_VALUE_BASIC_INFORMATION

*Type Alias*: `*mut KEY_VALUE_BASIC_INFORMATION`



## ntapi::ntregapi::PKEY_VALUE_ENTRY

*Type Alias*: `*mut KEY_VALUE_ENTRY`



## ntapi::ntregapi::PKEY_VALUE_FULL_INFORMATION

*Type Alias*: `*mut KEY_VALUE_FULL_INFORMATION`



## ntapi::ntregapi::PKEY_VALUE_LAYER_INFORMATION

*Type Alias*: `*mut KEY_VALUE_LAYER_INFORMATION`



## ntapi::ntregapi::PKEY_VALUE_PARTIAL_INFORMATION

*Type Alias*: `*mut KEY_VALUE_PARTIAL_INFORMATION`



## ntapi::ntregapi::PKEY_VALUE_PARTIAL_INFORMATION_ALIGN64

*Type Alias*: `*mut KEY_VALUE_PARTIAL_INFORMATION_ALIGN64`



## ntapi::ntregapi::PKEY_VIRTUALIZATION_INFORMATION

*Type Alias*: `*mut KEY_VIRTUALIZATION_INFORMATION`



## ntapi::ntregapi::PKEY_WOW64_FLAGS_INFORMATION

*Type Alias*: `*mut KEY_WOW64_FLAGS_INFORMATION`



## ntapi::ntregapi::PKEY_WRITE_TIME_INFORMATION

*Type Alias*: `*mut KEY_WRITE_TIME_INFORMATION`



## ntapi::ntregapi::PREG_NOTIFY_INFORMATION

*Type Alias*: `*mut REG_NOTIFY_INFORMATION`



## ntapi::ntregapi::REG_ACTION

*Type Alias*: `u32`



## ntapi::ntregapi::REG_FORCE_UNLOAD

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntregapi::REG_INIT_BOOT_ACCEPTED_BASE

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntregapi::REG_INIT_BOOT_ACCEPTED_MAX

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntregapi::REG_INIT_BOOT_SETUP

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntregapi::REG_INIT_BOOT_SM

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntregapi::REG_MAX_KEY_NAME_LENGTH

*Constant*: `u32`



## ntapi::ntregapi::REG_MAX_KEY_VALUE_NAME_LENGTH

*Constant*: `u32`



## ntapi::ntregapi::REG_NOTIFY_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `Action: REG_ACTION`
- `KeyLength: winapi::shared::ntdef::ULONG`
- `Key: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REG_NOTIFY_INFORMATION`



## ntapi::ntregapi::REG_UNLOAD_LEGAL_FLAGS

*Constant*: `winapi::shared::ntdef::ULONG`



