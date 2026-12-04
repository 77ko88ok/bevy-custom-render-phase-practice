**winapi > um > timezoneapi**

# Module: um::timezoneapi

## Contents

**Structs**

- [`DYNAMIC_TIME_ZONE_INFORMATION`](#dynamic_time_zone_information)
- [`TIME_ZONE_INFORMATION`](#time_zone_information)

**Functions**

- [`EnumDynamicTimeZoneInformation`](#enumdynamictimezoneinformation)
- [`FileTimeToSystemTime`](#filetimetosystemtime)
- [`GetDynamicTimeZoneInformation`](#getdynamictimezoneinformation)
- [`GetDynamicTimeZoneInformationEffectiveYears`](#getdynamictimezoneinformationeffectiveyears)
- [`GetTimeZoneInformation`](#gettimezoneinformation)
- [`GetTimeZoneInformationForYear`](#gettimezoneinformationforyear)
- [`SetDynamicTimeZoneInformation`](#setdynamictimezoneinformation)
- [`SetTimeZoneInformation`](#settimezoneinformation)
- [`SystemTimeToFileTime`](#systemtimetofiletime)
- [`SystemTimeToTzSpecificLocalTime`](#systemtimetotzspecificlocaltime)
- [`SystemTimeToTzSpecificLocalTimeEx`](#systemtimetotzspecificlocaltimeex)
- [`TzSpecificLocalTimeToSystemTime`](#tzspecificlocaltimetosystemtime)
- [`TzSpecificLocalTimeToSystemTimeEx`](#tzspecificlocaltimetosystemtimeex)

**Constants**

- [`TIME_ZONE_ID_INVALID`](#time_zone_id_invalid)

**Type Aliases**

- [`LPTIME_ZONE_INFORMATION`](#lptime_zone_information)
- [`PDYNAMIC_TIME_ZONE_INFORMATION`](#pdynamic_time_zone_information)
- [`PTIME_ZONE_INFORMATION`](#ptime_zone_information)

---

## winapi::um::timezoneapi::DYNAMIC_TIME_ZONE_INFORMATION

*Struct*

**Fields:**
- `Bias: um::winnt::LONG`
- `StandardName: [um::winnt::WCHAR; 32]`
- `StandardDate: um::minwinbase::SYSTEMTIME`
- `StandardBias: um::winnt::LONG`
- `DaylightName: [um::winnt::WCHAR; 32]`
- `DaylightDate: um::minwinbase::SYSTEMTIME`
- `DaylightBias: um::winnt::LONG`
- `TimeZoneKeyName: [um::winnt::WCHAR; 128]`
- `DynamicDaylightTimeDisabled: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DYNAMIC_TIME_ZONE_INFORMATION`



## winapi::um::timezoneapi::EnumDynamicTimeZoneInformation

*Function*

```rust
fn EnumDynamicTimeZoneInformation(dwIndex: DWORD, lpTimeZoneInformation: PDYNAMIC_TIME_ZONE_INFORMATION) -> DWORD
```



## winapi::um::timezoneapi::FileTimeToSystemTime

*Function*

```rust
fn FileTimeToSystemTime(lpFileTime: *const FILETIME, lpSystemTime: LPSYSTEMTIME) -> BOOL
```



## winapi::um::timezoneapi::GetDynamicTimeZoneInformation

*Function*

```rust
fn GetDynamicTimeZoneInformation(pTimeZoneInformation: PDYNAMIC_TIME_ZONE_INFORMATION) -> DWORD
```



## winapi::um::timezoneapi::GetDynamicTimeZoneInformationEffectiveYears

*Function*

```rust
fn GetDynamicTimeZoneInformationEffectiveYears(lpTimeZoneInformation: PDYNAMIC_TIME_ZONE_INFORMATION, FirstYear: LPDWORD, LastYear: LPDWORD) -> DWORD
```



## winapi::um::timezoneapi::GetTimeZoneInformation

*Function*

```rust
fn GetTimeZoneInformation(lpTimeZoneInformation: LPTIME_ZONE_INFORMATION) -> DWORD
```



## winapi::um::timezoneapi::GetTimeZoneInformationForYear

*Function*

```rust
fn GetTimeZoneInformationForYear(wYear: USHORT, pdtzi: PDYNAMIC_TIME_ZONE_INFORMATION, ptzi: LPTIME_ZONE_INFORMATION) -> BOOL
```



## winapi::um::timezoneapi::LPTIME_ZONE_INFORMATION

*Type Alias*: `*mut TIME_ZONE_INFORMATION`



## winapi::um::timezoneapi::PDYNAMIC_TIME_ZONE_INFORMATION

*Type Alias*: `*mut DYNAMIC_TIME_ZONE_INFORMATION`



## winapi::um::timezoneapi::PTIME_ZONE_INFORMATION

*Type Alias*: `*mut TIME_ZONE_INFORMATION`



## winapi::um::timezoneapi::SetDynamicTimeZoneInformation

*Function*

```rust
fn SetDynamicTimeZoneInformation(lpTimeZoneInformation: *const DYNAMIC_TIME_ZONE_INFORMATION) -> BOOL
```



## winapi::um::timezoneapi::SetTimeZoneInformation

*Function*

```rust
fn SetTimeZoneInformation(lpTimeZoneInformation: *const TIME_ZONE_INFORMATION) -> BOOL
```



## winapi::um::timezoneapi::SystemTimeToFileTime

*Function*

```rust
fn SystemTimeToFileTime(lpSystemTime: *const SYSTEMTIME, lpFileTime: LPFILETIME) -> BOOL
```



## winapi::um::timezoneapi::SystemTimeToTzSpecificLocalTime

*Function*

```rust
fn SystemTimeToTzSpecificLocalTime(lpTimeZoneInformation: *const TIME_ZONE_INFORMATION, lpUniversalTime: *const SYSTEMTIME, lpLocalTime: LPSYSTEMTIME) -> BOOL
```



## winapi::um::timezoneapi::SystemTimeToTzSpecificLocalTimeEx

*Function*

```rust
fn SystemTimeToTzSpecificLocalTimeEx(lpTimeZoneInformation: *const DYNAMIC_TIME_ZONE_INFORMATION, lpUniversalTime: *const SYSTEMTIME, lpLocalTime: LPSYSTEMTIME) -> BOOL
```



## winapi::um::timezoneapi::TIME_ZONE_ID_INVALID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::timezoneapi::TIME_ZONE_INFORMATION

*Struct*

**Fields:**
- `Bias: um::winnt::LONG`
- `StandardName: [um::winnt::WCHAR; 32]`
- `StandardDate: um::minwinbase::SYSTEMTIME`
- `StandardBias: um::winnt::LONG`
- `DaylightName: [um::winnt::WCHAR; 32]`
- `DaylightDate: um::minwinbase::SYSTEMTIME`
- `DaylightBias: um::winnt::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TIME_ZONE_INFORMATION`



## winapi::um::timezoneapi::TzSpecificLocalTimeToSystemTime

*Function*

```rust
fn TzSpecificLocalTimeToSystemTime(lpTimeZoneInformation: *const TIME_ZONE_INFORMATION, lpLocalTime: *const SYSTEMTIME, lpUniversalTime: LPSYSTEMTIME) -> BOOL
```



## winapi::um::timezoneapi::TzSpecificLocalTimeToSystemTimeEx

*Function*

```rust
fn TzSpecificLocalTimeToSystemTimeEx(lpTimeZoneInformation: *const DYNAMIC_TIME_ZONE_INFORMATION, lpLocalTime: *const SYSTEMTIME, lpUniversalTime: LPSYSTEMTIME) -> BOOL
```



