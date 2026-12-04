**ntapi > subprocesstag**

# Module: subprocesstag

## Contents

**Structs**

- [`TAG_INFO_NAMES_REFERENCING_MODULE`](#tag_info_names_referencing_module)
- [`TAG_INFO_NAMES_REFERENCING_MODULE_IN_PARAMS`](#tag_info_names_referencing_module_in_params)
- [`TAG_INFO_NAMES_REFERENCING_MODULE_OUT_PARAMS`](#tag_info_names_referencing_module_out_params)
- [`TAG_INFO_NAME_FROM_TAG`](#tag_info_name_from_tag)
- [`TAG_INFO_NAME_FROM_TAG_IN_PARAMS`](#tag_info_name_from_tag_in_params)
- [`TAG_INFO_NAME_FROM_TAG_OUT_PARAMS`](#tag_info_name_from_tag_out_params)
- [`TAG_INFO_NAME_TAG_MAPPING`](#tag_info_name_tag_mapping)
- [`TAG_INFO_NAME_TAG_MAPPING_ELEMENT`](#tag_info_name_tag_mapping_element)
- [`TAG_INFO_NAME_TAG_MAPPING_IN_PARAMS`](#tag_info_name_tag_mapping_in_params)
- [`TAG_INFO_NAME_TAG_MAPPING_OUT_PARAMS`](#tag_info_name_tag_mapping_out_params)

**Functions**

- [`I_QueryTagInformation`](#i_querytaginformation)

**Constants**

- [`eTagInfoLevelMax`](#etaginfolevelmax)
- [`eTagInfoLevelNameFromTag`](#etaginfolevelnamefromtag)
- [`eTagInfoLevelNameTagMapping`](#etaginfolevelnametagmapping)
- [`eTagInfoLevelNamesReferencingModule`](#etaginfolevelnamesreferencingmodule)
- [`eTagTypeMax`](#etagtypemax)
- [`eTagTypeService`](#etagtypeservice)

**Type Aliases**

- [`PQUERY_TAG_INFORMATION`](#pquery_tag_information)
- [`PTAG_INFO_NAMES_REFERENCING_MODULE`](#ptag_info_names_referencing_module)
- [`PTAG_INFO_NAMES_REFERENCING_MODULE_IN_PARAMS`](#ptag_info_names_referencing_module_in_params)
- [`PTAG_INFO_NAMES_REFERENCING_MODULE_OUT_PARAMS`](#ptag_info_names_referencing_module_out_params)
- [`PTAG_INFO_NAME_FROM_TAG`](#ptag_info_name_from_tag)
- [`PTAG_INFO_NAME_FROM_TAG_IN_PARAMS`](#ptag_info_name_from_tag_in_params)
- [`PTAG_INFO_NAME_FROM_TAG_OUT_PARAMS`](#ptag_info_name_from_tag_out_params)
- [`PTAG_INFO_NAME_TAG_MAPPING`](#ptag_info_name_tag_mapping)
- [`PTAG_INFO_NAME_TAG_MAPPING_ELEMENT`](#ptag_info_name_tag_mapping_element)
- [`PTAG_INFO_NAME_TAG_MAPPING_IN_PARAMS`](#ptag_info_name_tag_mapping_in_params)
- [`PTAG_INFO_NAME_TAG_MAPPING_OUT_PARAMS`](#ptag_info_name_tag_mapping_out_params)
- [`TAG_INFO_LEVEL`](#tag_info_level)
- [`TAG_TYPE`](#tag_type)

---

## ntapi::subprocesstag::I_QueryTagInformation

*Function*

```rust
fn I_QueryTagInformation(pszMachineName: LPCWSTR, eInfoLevel: TAG_INFO_LEVEL, pTagInfo: PVOID) -> DWORD
```



## ntapi::subprocesstag::PQUERY_TAG_INFORMATION

*Type Alias*: `Option<fn(...)>`



## ntapi::subprocesstag::PTAG_INFO_NAMES_REFERENCING_MODULE

*Type Alias*: `*mut TAG_INFO_NAMES_REFERENCING_MODULE`



## ntapi::subprocesstag::PTAG_INFO_NAMES_REFERENCING_MODULE_IN_PARAMS

*Type Alias*: `*mut TAG_INFO_NAMES_REFERENCING_MODULE_IN_PARAMS`



## ntapi::subprocesstag::PTAG_INFO_NAMES_REFERENCING_MODULE_OUT_PARAMS

*Type Alias*: `*mut TAG_INFO_NAMES_REFERENCING_MODULE_OUT_PARAMS`



## ntapi::subprocesstag::PTAG_INFO_NAME_FROM_TAG

*Type Alias*: `*mut TAG_INFO_NAME_FROM_TAG`



## ntapi::subprocesstag::PTAG_INFO_NAME_FROM_TAG_IN_PARAMS

*Type Alias*: `*mut TAG_INFO_NAME_FROM_TAG_IN_PARAMS`



## ntapi::subprocesstag::PTAG_INFO_NAME_FROM_TAG_OUT_PARAMS

*Type Alias*: `*mut TAG_INFO_NAME_FROM_TAG_OUT_PARAMS`



## ntapi::subprocesstag::PTAG_INFO_NAME_TAG_MAPPING

*Type Alias*: `*mut TAG_INFO_NAME_TAG_MAPPING`



## ntapi::subprocesstag::PTAG_INFO_NAME_TAG_MAPPING_ELEMENT

*Type Alias*: `*mut TAG_INFO_NAME_TAG_MAPPING_ELEMENT`



## ntapi::subprocesstag::PTAG_INFO_NAME_TAG_MAPPING_IN_PARAMS

*Type Alias*: `*mut TAG_INFO_NAME_TAG_MAPPING_IN_PARAMS`



## ntapi::subprocesstag::PTAG_INFO_NAME_TAG_MAPPING_OUT_PARAMS

*Type Alias*: `*mut TAG_INFO_NAME_TAG_MAPPING_OUT_PARAMS`



## ntapi::subprocesstag::TAG_INFO_LEVEL

*Type Alias*: `u32`



## ntapi::subprocesstag::TAG_INFO_NAMES_REFERENCING_MODULE

*Struct*

**Fields:**
- `InParams: TAG_INFO_NAMES_REFERENCING_MODULE_IN_PARAMS`
- `OutParams: TAG_INFO_NAMES_REFERENCING_MODULE_OUT_PARAMS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAMES_REFERENCING_MODULE`



## ntapi::subprocesstag::TAG_INFO_NAMES_REFERENCING_MODULE_IN_PARAMS

*Struct*

**Fields:**
- `dwPid: winapi::shared::minwindef::DWORD`
- `pszModule: winapi::shared::ntdef::LPWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAMES_REFERENCING_MODULE_IN_PARAMS`



## ntapi::subprocesstag::TAG_INFO_NAMES_REFERENCING_MODULE_OUT_PARAMS

*Struct*

**Fields:**
- `eTagType: winapi::shared::minwindef::DWORD`
- `pmszNames: winapi::shared::ntdef::LPWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAMES_REFERENCING_MODULE_OUT_PARAMS`



## ntapi::subprocesstag::TAG_INFO_NAME_FROM_TAG

*Struct*

**Fields:**
- `InParams: TAG_INFO_NAME_FROM_TAG_IN_PARAMS`
- `OutParams: TAG_INFO_NAME_FROM_TAG_OUT_PARAMS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAME_FROM_TAG`



## ntapi::subprocesstag::TAG_INFO_NAME_FROM_TAG_IN_PARAMS

*Struct*

**Fields:**
- `dwPid: winapi::shared::minwindef::DWORD`
- `dwTag: winapi::shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAME_FROM_TAG_IN_PARAMS`



## ntapi::subprocesstag::TAG_INFO_NAME_FROM_TAG_OUT_PARAMS

*Struct*

**Fields:**
- `eTagType: winapi::shared::minwindef::DWORD`
- `pszName: winapi::shared::ntdef::LPWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAME_FROM_TAG_OUT_PARAMS`



## ntapi::subprocesstag::TAG_INFO_NAME_TAG_MAPPING

*Struct*

**Fields:**
- `InParams: TAG_INFO_NAME_TAG_MAPPING_IN_PARAMS`
- `pOutParams: PTAG_INFO_NAME_TAG_MAPPING_OUT_PARAMS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAME_TAG_MAPPING`



## ntapi::subprocesstag::TAG_INFO_NAME_TAG_MAPPING_ELEMENT

*Struct*

**Fields:**
- `eTagType: winapi::shared::minwindef::DWORD`
- `dwTag: winapi::shared::minwindef::DWORD`
- `pszName: winapi::shared::ntdef::LPWSTR`
- `pszGroupName: winapi::shared::ntdef::LPWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAME_TAG_MAPPING_ELEMENT`



## ntapi::subprocesstag::TAG_INFO_NAME_TAG_MAPPING_IN_PARAMS

*Struct*

**Fields:**
- `dwPid: winapi::shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAME_TAG_MAPPING_IN_PARAMS`



## ntapi::subprocesstag::TAG_INFO_NAME_TAG_MAPPING_OUT_PARAMS

*Struct*

**Fields:**
- `cElements: winapi::shared::minwindef::DWORD`
- `pNameTagMappingElements: PTAG_INFO_NAME_TAG_MAPPING_ELEMENT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAG_INFO_NAME_TAG_MAPPING_OUT_PARAMS`



## ntapi::subprocesstag::TAG_TYPE

*Type Alias*: `u32`



## ntapi::subprocesstag::eTagInfoLevelMax

*Constant*: `TAG_INFO_LEVEL`



## ntapi::subprocesstag::eTagInfoLevelNameFromTag

*Constant*: `TAG_INFO_LEVEL`



## ntapi::subprocesstag::eTagInfoLevelNameTagMapping

*Constant*: `TAG_INFO_LEVEL`



## ntapi::subprocesstag::eTagInfoLevelNamesReferencingModule

*Constant*: `TAG_INFO_LEVEL`



## ntapi::subprocesstag::eTagTypeMax

*Constant*: `TAG_TYPE`



## ntapi::subprocesstag::eTagTypeService

*Constant*: `TAG_TYPE`



