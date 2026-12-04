**winapi > um > lsalookup**

# Module: um::lsalookup

## Contents

**Structs**

- [`LSA_OBJECT_ATTRIBUTES`](#lsa_object_attributes)
- [`LSA_REFERENCED_DOMAIN_LIST`](#lsa_referenced_domain_list)
- [`LSA_STRING`](#lsa_string)
- [`LSA_TRANSLATED_NAME`](#lsa_translated_name)
- [`LSA_TRANSLATED_SID2`](#lsa_translated_sid2)
- [`LSA_TRUST_INFORMATION`](#lsa_trust_information)
- [`LSA_UNICODE_STRING`](#lsa_unicode_string)
- [`POLICY_ACCOUNT_DOMAIN_INFO`](#policy_account_domain_info)
- [`POLICY_DNS_DOMAIN_INFO`](#policy_dns_domain_info)

**Functions**

- [`LsaLookupClose`](#lsalookupclose)
- [`LsaLookupFreeMemory`](#lsalookupfreememory)
- [`LsaLookupGetDomainInfo`](#lsalookupgetdomaininfo)
- [`LsaLookupOpenLocalPolicy`](#lsalookupopenlocalpolicy)
- [`LsaLookupTranslateNames`](#lsalookuptranslatenames)
- [`LsaLookupTranslateSids`](#lsalookuptranslatesids)

**Constants**

- [`AccountDomainInformation`](#accountdomaininformation)
- [`DnsDomainInformation`](#dnsdomaininformation)
- [`LOOKUP_TRANSLATE_NAMES`](#lookup_translate_names)
- [`LOOKUP_VIEW_LOCAL_INFORMATION`](#lookup_view_local_information)

**Type Aliases**

- [`LSA_LOOKUP_DOMAIN_INFO_CLASS`](#lsa_lookup_domain_info_class)
- [`LSA_LOOKUP_HANDLE`](#lsa_lookup_handle)
- [`PLSA_LOOKUP_DOMAIN_INFO_CLASS`](#plsa_lookup_domain_info_class)
- [`PLSA_LOOKUP_HANDLE`](#plsa_lookup_handle)
- [`PLSA_OBJECT_ATTRIBUTES`](#plsa_object_attributes)
- [`PLSA_REFERENCED_DOMAIN_LIST`](#plsa_referenced_domain_list)
- [`PLSA_STRING`](#plsa_string)
- [`PLSA_TRANSLATED_NAME`](#plsa_translated_name)
- [`PLSA_TRANSLATED_SID2`](#plsa_translated_sid2)
- [`PLSA_TRUST_INFORMATION`](#plsa_trust_information)
- [`PLSA_UNICODE_STRING`](#plsa_unicode_string)
- [`PPOLICY_ACCOUNT_DOMAIN_INFO`](#ppolicy_account_domain_info)
- [`PPOLICY_DNS_DOMAIN_INFO`](#ppolicy_dns_domain_info)

---

## winapi::um::lsalookup::AccountDomainInformation

*Constant*: `LSA_LOOKUP_DOMAIN_INFO_CLASS`



## winapi::um::lsalookup::DnsDomainInformation

*Constant*: `LSA_LOOKUP_DOMAIN_INFO_CLASS`



## winapi::um::lsalookup::LOOKUP_TRANSLATE_NAMES

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::lsalookup::LOOKUP_VIEW_LOCAL_INFORMATION

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::lsalookup::LSA_LOOKUP_DOMAIN_INFO_CLASS

*Type Alias*: `u32`



## winapi::um::lsalookup::LSA_LOOKUP_HANDLE

*Type Alias*: `um::winnt::PVOID`



## winapi::um::lsalookup::LSA_OBJECT_ATTRIBUTES

*Struct*

**Fields:**
- `Length: shared::minwindef::ULONG`
- `RootDirectory: um::winnt::HANDLE`
- `ObjectName: PLSA_UNICODE_STRING`
- `Attributes: shared::minwindef::ULONG`
- `SecurityDescriptor: um::winnt::PVOID`
- `SecurityQualityOfService: um::winnt::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_OBJECT_ATTRIBUTES`



## winapi::um::lsalookup::LSA_REFERENCED_DOMAIN_LIST

*Struct*

**Fields:**
- `Entries: shared::minwindef::ULONG`
- `Domains: PLSA_TRUST_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_REFERENCED_DOMAIN_LIST`



## winapi::um::lsalookup::LSA_STRING

*Struct*

**Fields:**
- `Length: shared::minwindef::USHORT`
- `MaximumLength: shared::minwindef::USHORT`
- `Buffer: um::winnt::PCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_STRING`



## winapi::um::lsalookup::LSA_TRANSLATED_NAME

*Struct*

**Fields:**
- `Use: um::winnt::SID_NAME_USE`
- `Name: LSA_UNICODE_STRING`
- `DomainIndex: um::winnt::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_TRANSLATED_NAME`



## winapi::um::lsalookup::LSA_TRANSLATED_SID2

*Struct*

**Fields:**
- `Use: um::winnt::SID_NAME_USE`
- `Sid: um::winnt::PSID`
- `DomainIndex: um::winnt::LONG`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_TRANSLATED_SID2`



## winapi::um::lsalookup::LSA_TRUST_INFORMATION

*Struct*

**Fields:**
- `Name: LSA_UNICODE_STRING`
- `Sid: um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_TRUST_INFORMATION`



## winapi::um::lsalookup::LSA_UNICODE_STRING

*Struct*

**Fields:**
- `Length: shared::minwindef::USHORT`
- `MaximumLength: shared::minwindef::USHORT`
- `Buffer: um::winnt::PWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_UNICODE_STRING`



## winapi::um::lsalookup::LsaLookupClose

*Function*

```rust
fn LsaLookupClose(ObjectHandle: LSA_LOOKUP_HANDLE) -> NTSTATUS
```



## winapi::um::lsalookup::LsaLookupFreeMemory

*Function*

```rust
fn LsaLookupFreeMemory(Buffer: PVOID) -> NTSTATUS
```



## winapi::um::lsalookup::LsaLookupGetDomainInfo

*Function*

```rust
fn LsaLookupGetDomainInfo(PolicyHandle: LSA_LOOKUP_HANDLE, DomainInfoClass: LSA_LOOKUP_DOMAIN_INFO_CLASS, DomainInfo: *mut PVOID) -> NTSTATUS
```



## winapi::um::lsalookup::LsaLookupOpenLocalPolicy

*Function*

```rust
fn LsaLookupOpenLocalPolicy(ObjectAttributes: PLSA_OBJECT_ATTRIBUTES, AccessMask: ACCESS_MASK, PolicyHandle: PLSA_LOOKUP_HANDLE) -> NTSTATUS
```



## winapi::um::lsalookup::LsaLookupTranslateNames

*Function*

```rust
fn LsaLookupTranslateNames(PolicyHandle: LSA_LOOKUP_HANDLE, Flags: ULONG, Count: ULONG, Names: PLSA_UNICODE_STRING, ReferencedDomains: *mut PLSA_REFERENCED_DOMAIN_LIST, Sids: *mut PLSA_TRANSLATED_SID2) -> NTSTATUS
```



## winapi::um::lsalookup::LsaLookupTranslateSids

*Function*

```rust
fn LsaLookupTranslateSids(PolicyHandle: LSA_LOOKUP_HANDLE, Count: ULONG, Sids: *mut PSID, ReferencedDomains: *mut PLSA_REFERENCED_DOMAIN_LIST, Names: *mut PLSA_TRANSLATED_NAME) -> NTSTATUS
```



## winapi::um::lsalookup::PLSA_LOOKUP_DOMAIN_INFO_CLASS

*Type Alias*: `*mut LSA_LOOKUP_DOMAIN_INFO_CLASS`



## winapi::um::lsalookup::PLSA_LOOKUP_HANDLE

*Type Alias*: `*mut um::winnt::PVOID`



## winapi::um::lsalookup::PLSA_OBJECT_ATTRIBUTES

*Type Alias*: `*mut LSA_OBJECT_ATTRIBUTES`



## winapi::um::lsalookup::PLSA_REFERENCED_DOMAIN_LIST

*Type Alias*: `*mut LSA_REFERENCED_DOMAIN_LIST`



## winapi::um::lsalookup::PLSA_STRING

*Type Alias*: `*mut LSA_STRING`



## winapi::um::lsalookup::PLSA_TRANSLATED_NAME

*Type Alias*: `*mut LSA_TRANSLATED_NAME`



## winapi::um::lsalookup::PLSA_TRANSLATED_SID2

*Type Alias*: `*mut LSA_TRANSLATED_SID2`



## winapi::um::lsalookup::PLSA_TRUST_INFORMATION

*Type Alias*: `*mut LSA_TRUST_INFORMATION`



## winapi::um::lsalookup::PLSA_UNICODE_STRING

*Type Alias*: `*mut LSA_UNICODE_STRING`



## winapi::um::lsalookup::POLICY_ACCOUNT_DOMAIN_INFO

*Struct*

**Fields:**
- `DomainName: LSA_UNICODE_STRING`
- `DomainSid: um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_ACCOUNT_DOMAIN_INFO`



## winapi::um::lsalookup::POLICY_DNS_DOMAIN_INFO

*Struct*

**Fields:**
- `Name: LSA_UNICODE_STRING`
- `DnsDomainName: LSA_UNICODE_STRING`
- `DnsForestName: LSA_UNICODE_STRING`
- `DomainGuid: shared::guiddef::GUID`
- `Sid: um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_DNS_DOMAIN_INFO`



## winapi::um::lsalookup::PPOLICY_ACCOUNT_DOMAIN_INFO

*Type Alias*: `*mut POLICY_ACCOUNT_DOMAIN_INFO`



## winapi::um::lsalookup::PPOLICY_DNS_DOMAIN_INFO

*Type Alias*: `*mut POLICY_DNS_DOMAIN_INFO`



