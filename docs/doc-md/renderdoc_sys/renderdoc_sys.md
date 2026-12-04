**renderdoc_sys**

# Module: renderdoc_sys

## Contents

**Structs**

- [`RENDERDOC_API_1_6_0`](#renderdoc_api_1_6_0)

**Unions**

- [`RENDERDOC_API_1_6_0__bindgen_ty_1`](#renderdoc_api_1_6_0__bindgen_ty_1)
- [`RENDERDOC_API_1_6_0__bindgen_ty_2`](#renderdoc_api_1_6_0__bindgen_ty_2)
- [`RENDERDOC_API_1_6_0__bindgen_ty_3`](#renderdoc_api_1_6_0__bindgen_ty_3)
- [`RENDERDOC_API_1_6_0__bindgen_ty_4`](#renderdoc_api_1_6_0__bindgen_ty_4)

**Constants**

- [`eRENDERDOC_API_Version_1_0_0`](#erenderdoc_api_version_1_0_0)
- [`eRENDERDOC_API_Version_1_0_1`](#erenderdoc_api_version_1_0_1)
- [`eRENDERDOC_API_Version_1_0_2`](#erenderdoc_api_version_1_0_2)
- [`eRENDERDOC_API_Version_1_1_0`](#erenderdoc_api_version_1_1_0)
- [`eRENDERDOC_API_Version_1_1_1`](#erenderdoc_api_version_1_1_1)
- [`eRENDERDOC_API_Version_1_1_2`](#erenderdoc_api_version_1_1_2)
- [`eRENDERDOC_API_Version_1_2_0`](#erenderdoc_api_version_1_2_0)
- [`eRENDERDOC_API_Version_1_3_0`](#erenderdoc_api_version_1_3_0)
- [`eRENDERDOC_API_Version_1_4_0`](#erenderdoc_api_version_1_4_0)
- [`eRENDERDOC_API_Version_1_4_1`](#erenderdoc_api_version_1_4_1)
- [`eRENDERDOC_API_Version_1_4_2`](#erenderdoc_api_version_1_4_2)
- [`eRENDERDOC_API_Version_1_5_0`](#erenderdoc_api_version_1_5_0)
- [`eRENDERDOC_API_Version_1_6_0`](#erenderdoc_api_version_1_6_0)
- [`eRENDERDOC_Key_0`](#erenderdoc_key_0)
- [`eRENDERDOC_Key_1`](#erenderdoc_key_1)
- [`eRENDERDOC_Key_2`](#erenderdoc_key_2)
- [`eRENDERDOC_Key_3`](#erenderdoc_key_3)
- [`eRENDERDOC_Key_4`](#erenderdoc_key_4)
- [`eRENDERDOC_Key_5`](#erenderdoc_key_5)
- [`eRENDERDOC_Key_6`](#erenderdoc_key_6)
- [`eRENDERDOC_Key_7`](#erenderdoc_key_7)
- [`eRENDERDOC_Key_8`](#erenderdoc_key_8)
- [`eRENDERDOC_Key_9`](#erenderdoc_key_9)
- [`eRENDERDOC_Key_A`](#erenderdoc_key_a)
- [`eRENDERDOC_Key_B`](#erenderdoc_key_b)
- [`eRENDERDOC_Key_Backspace`](#erenderdoc_key_backspace)
- [`eRENDERDOC_Key_C`](#erenderdoc_key_c)
- [`eRENDERDOC_Key_D`](#erenderdoc_key_d)
- [`eRENDERDOC_Key_Delete`](#erenderdoc_key_delete)
- [`eRENDERDOC_Key_Divide`](#erenderdoc_key_divide)
- [`eRENDERDOC_Key_E`](#erenderdoc_key_e)
- [`eRENDERDOC_Key_End`](#erenderdoc_key_end)
- [`eRENDERDOC_Key_F`](#erenderdoc_key_f)
- [`eRENDERDOC_Key_F1`](#erenderdoc_key_f1)
- [`eRENDERDOC_Key_F10`](#erenderdoc_key_f10)
- [`eRENDERDOC_Key_F11`](#erenderdoc_key_f11)
- [`eRENDERDOC_Key_F12`](#erenderdoc_key_f12)
- [`eRENDERDOC_Key_F2`](#erenderdoc_key_f2)
- [`eRENDERDOC_Key_F3`](#erenderdoc_key_f3)
- [`eRENDERDOC_Key_F4`](#erenderdoc_key_f4)
- [`eRENDERDOC_Key_F5`](#erenderdoc_key_f5)
- [`eRENDERDOC_Key_F6`](#erenderdoc_key_f6)
- [`eRENDERDOC_Key_F7`](#erenderdoc_key_f7)
- [`eRENDERDOC_Key_F8`](#erenderdoc_key_f8)
- [`eRENDERDOC_Key_F9`](#erenderdoc_key_f9)
- [`eRENDERDOC_Key_G`](#erenderdoc_key_g)
- [`eRENDERDOC_Key_H`](#erenderdoc_key_h)
- [`eRENDERDOC_Key_Home`](#erenderdoc_key_home)
- [`eRENDERDOC_Key_I`](#erenderdoc_key_i)
- [`eRENDERDOC_Key_Insert`](#erenderdoc_key_insert)
- [`eRENDERDOC_Key_J`](#erenderdoc_key_j)
- [`eRENDERDOC_Key_K`](#erenderdoc_key_k)
- [`eRENDERDOC_Key_L`](#erenderdoc_key_l)
- [`eRENDERDOC_Key_M`](#erenderdoc_key_m)
- [`eRENDERDOC_Key_Max`](#erenderdoc_key_max)
- [`eRENDERDOC_Key_Multiply`](#erenderdoc_key_multiply)
- [`eRENDERDOC_Key_N`](#erenderdoc_key_n)
- [`eRENDERDOC_Key_NonPrintable`](#erenderdoc_key_nonprintable)
- [`eRENDERDOC_Key_O`](#erenderdoc_key_o)
- [`eRENDERDOC_Key_P`](#erenderdoc_key_p)
- [`eRENDERDOC_Key_PageDn`](#erenderdoc_key_pagedn)
- [`eRENDERDOC_Key_PageUp`](#erenderdoc_key_pageup)
- [`eRENDERDOC_Key_Pause`](#erenderdoc_key_pause)
- [`eRENDERDOC_Key_Plus`](#erenderdoc_key_plus)
- [`eRENDERDOC_Key_PrtScrn`](#erenderdoc_key_prtscrn)
- [`eRENDERDOC_Key_Q`](#erenderdoc_key_q)
- [`eRENDERDOC_Key_R`](#erenderdoc_key_r)
- [`eRENDERDOC_Key_S`](#erenderdoc_key_s)
- [`eRENDERDOC_Key_Subtract`](#erenderdoc_key_subtract)
- [`eRENDERDOC_Key_T`](#erenderdoc_key_t)
- [`eRENDERDOC_Key_Tab`](#erenderdoc_key_tab)
- [`eRENDERDOC_Key_U`](#erenderdoc_key_u)
- [`eRENDERDOC_Key_V`](#erenderdoc_key_v)
- [`eRENDERDOC_Key_W`](#erenderdoc_key_w)
- [`eRENDERDOC_Key_X`](#erenderdoc_key_x)
- [`eRENDERDOC_Key_Y`](#erenderdoc_key_y)
- [`eRENDERDOC_Key_Z`](#erenderdoc_key_z)
- [`eRENDERDOC_Option_APIValidation`](#erenderdoc_option_apivalidation)
- [`eRENDERDOC_Option_AllowFullscreen`](#erenderdoc_option_allowfullscreen)
- [`eRENDERDOC_Option_AllowUnsupportedVendorExtensions`](#erenderdoc_option_allowunsupportedvendorextensions)
- [`eRENDERDOC_Option_AllowVSync`](#erenderdoc_option_allowvsync)
- [`eRENDERDOC_Option_CaptureAllCmdLists`](#erenderdoc_option_captureallcmdlists)
- [`eRENDERDOC_Option_CaptureCallstacks`](#erenderdoc_option_capturecallstacks)
- [`eRENDERDOC_Option_CaptureCallstacksOnlyActions`](#erenderdoc_option_capturecallstacksonlyactions)
- [`eRENDERDOC_Option_CaptureCallstacksOnlyDraws`](#erenderdoc_option_capturecallstacksonlydraws)
- [`eRENDERDOC_Option_DebugDeviceMode`](#erenderdoc_option_debugdevicemode)
- [`eRENDERDOC_Option_DebugOutputMute`](#erenderdoc_option_debugoutputmute)
- [`eRENDERDOC_Option_DelayForDebugger`](#erenderdoc_option_delayfordebugger)
- [`eRENDERDOC_Option_HookIntoChildren`](#erenderdoc_option_hookintochildren)
- [`eRENDERDOC_Option_RefAllResources`](#erenderdoc_option_refallresources)
- [`eRENDERDOC_Option_SaveAllInitials`](#erenderdoc_option_saveallinitials)
- [`eRENDERDOC_Option_SoftMemoryLimit`](#erenderdoc_option_softmemorylimit)
- [`eRENDERDOC_Option_VerifyBufferAccess`](#erenderdoc_option_verifybufferaccess)
- [`eRENDERDOC_Option_VerifyMapWrites`](#erenderdoc_option_verifymapwrites)
- [`eRENDERDOC_Overlay_All`](#erenderdoc_overlay_all)
- [`eRENDERDOC_Overlay_CaptureList`](#erenderdoc_overlay_capturelist)
- [`eRENDERDOC_Overlay_Default`](#erenderdoc_overlay_default)
- [`eRENDERDOC_Overlay_Enabled`](#erenderdoc_overlay_enabled)
- [`eRENDERDOC_Overlay_FrameNumber`](#erenderdoc_overlay_framenumber)
- [`eRENDERDOC_Overlay_FrameRate`](#erenderdoc_overlay_framerate)
- [`eRENDERDOC_Overlay_None`](#erenderdoc_overlay_none)

**Type Aliases**

- [`RENDERDOC_API_1_0_0`](#renderdoc_api_1_0_0)
- [`RENDERDOC_API_1_0_1`](#renderdoc_api_1_0_1)
- [`RENDERDOC_API_1_0_2`](#renderdoc_api_1_0_2)
- [`RENDERDOC_API_1_1_0`](#renderdoc_api_1_1_0)
- [`RENDERDOC_API_1_1_1`](#renderdoc_api_1_1_1)
- [`RENDERDOC_API_1_1_2`](#renderdoc_api_1_1_2)
- [`RENDERDOC_API_1_2_0`](#renderdoc_api_1_2_0)
- [`RENDERDOC_API_1_3_0`](#renderdoc_api_1_3_0)
- [`RENDERDOC_API_1_4_0`](#renderdoc_api_1_4_0)
- [`RENDERDOC_API_1_4_1`](#renderdoc_api_1_4_1)
- [`RENDERDOC_API_1_4_2`](#renderdoc_api_1_4_2)
- [`RENDERDOC_API_1_5_0`](#renderdoc_api_1_5_0)
- [`RENDERDOC_CaptureOption`](#renderdoc_captureoption)
- [`RENDERDOC_DevicePointer`](#renderdoc_devicepointer)
- [`RENDERDOC_InputButton`](#renderdoc_inputbutton)
- [`RENDERDOC_OverlayBits`](#renderdoc_overlaybits)
- [`RENDERDOC_Version`](#renderdoc_version)
- [`RENDERDOC_WindowHandle`](#renderdoc_windowhandle)
- [`pRENDERDOC_DiscardFrameCapture`](#prenderdoc_discardframecapture)
- [`pRENDERDOC_EndFrameCapture`](#prenderdoc_endframecapture)
- [`pRENDERDOC_GetAPI`](#prenderdoc_getapi)
- [`pRENDERDOC_GetAPIVersion`](#prenderdoc_getapiversion)
- [`pRENDERDOC_GetCapture`](#prenderdoc_getcapture)
- [`pRENDERDOC_GetCaptureFilePathTemplate`](#prenderdoc_getcapturefilepathtemplate)
- [`pRENDERDOC_GetCaptureOptionF32`](#prenderdoc_getcaptureoptionf32)
- [`pRENDERDOC_GetCaptureOptionU32`](#prenderdoc_getcaptureoptionu32)
- [`pRENDERDOC_GetLogFilePathTemplate`](#prenderdoc_getlogfilepathtemplate)
- [`pRENDERDOC_GetNumCaptures`](#prenderdoc_getnumcaptures)
- [`pRENDERDOC_GetOverlayBits`](#prenderdoc_getoverlaybits)
- [`pRENDERDOC_IsFrameCapturing`](#prenderdoc_isframecapturing)
- [`pRENDERDOC_IsRemoteAccessConnected`](#prenderdoc_isremoteaccessconnected)
- [`pRENDERDOC_IsTargetControlConnected`](#prenderdoc_istargetcontrolconnected)
- [`pRENDERDOC_LaunchReplayUI`](#prenderdoc_launchreplayui)
- [`pRENDERDOC_MaskOverlayBits`](#prenderdoc_maskoverlaybits)
- [`pRENDERDOC_RemoveHooks`](#prenderdoc_removehooks)
- [`pRENDERDOC_SetActiveWindow`](#prenderdoc_setactivewindow)
- [`pRENDERDOC_SetCaptureFileComments`](#prenderdoc_setcapturefilecomments)
- [`pRENDERDOC_SetCaptureFilePathTemplate`](#prenderdoc_setcapturefilepathtemplate)
- [`pRENDERDOC_SetCaptureKeys`](#prenderdoc_setcapturekeys)
- [`pRENDERDOC_SetCaptureOptionF32`](#prenderdoc_setcaptureoptionf32)
- [`pRENDERDOC_SetCaptureOptionU32`](#prenderdoc_setcaptureoptionu32)
- [`pRENDERDOC_SetCaptureTitle`](#prenderdoc_setcapturetitle)
- [`pRENDERDOC_SetFocusToggleKeys`](#prenderdoc_setfocustogglekeys)
- [`pRENDERDOC_SetLogFilePathTemplate`](#prenderdoc_setlogfilepathtemplate)
- [`pRENDERDOC_ShowReplayUI`](#prenderdoc_showreplayui)
- [`pRENDERDOC_Shutdown`](#prenderdoc_shutdown)
- [`pRENDERDOC_StartFrameCapture`](#prenderdoc_startframecapture)
- [`pRENDERDOC_TriggerCapture`](#prenderdoc_triggercapture)
- [`pRENDERDOC_TriggerMultiFrameCapture`](#prenderdoc_triggermultiframecapture)
- [`pRENDERDOC_UnloadCrashHandler`](#prenderdoc_unloadcrashhandler)

---

## renderdoc_sys::RENDERDOC_API_1_0_0

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_0_1

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_0_2

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_1_0

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_1_1

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_1_2

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_2_0

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_3_0

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_4_0

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_4_1

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_4_2

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_5_0

*Type Alias*: `RENDERDOC_API_1_6_0`



## renderdoc_sys::RENDERDOC_API_1_6_0

*Struct*

**Fields:**
- `GetAPIVersion: pRENDERDOC_GetAPIVersion`
- `SetCaptureOptionU32: pRENDERDOC_SetCaptureOptionU32`
- `SetCaptureOptionF32: pRENDERDOC_SetCaptureOptionF32`
- `GetCaptureOptionU32: pRENDERDOC_GetCaptureOptionU32`
- `GetCaptureOptionF32: pRENDERDOC_GetCaptureOptionF32`
- `SetFocusToggleKeys: pRENDERDOC_SetFocusToggleKeys`
- `SetCaptureKeys: pRENDERDOC_SetCaptureKeys`
- `GetOverlayBits: pRENDERDOC_GetOverlayBits`
- `MaskOverlayBits: pRENDERDOC_MaskOverlayBits`
- `__bindgen_anon_1: RENDERDOC_API_1_6_0__bindgen_ty_1`
- `UnloadCrashHandler: pRENDERDOC_UnloadCrashHandler`
- `__bindgen_anon_2: RENDERDOC_API_1_6_0__bindgen_ty_2`
- `__bindgen_anon_3: RENDERDOC_API_1_6_0__bindgen_ty_3`
- `GetNumCaptures: pRENDERDOC_GetNumCaptures`
- `GetCapture: pRENDERDOC_GetCapture`
- `TriggerCapture: pRENDERDOC_TriggerCapture`
- `__bindgen_anon_4: RENDERDOC_API_1_6_0__bindgen_ty_4`
- `LaunchReplayUI: pRENDERDOC_LaunchReplayUI`
- `SetActiveWindow: pRENDERDOC_SetActiveWindow`
- `StartFrameCapture: pRENDERDOC_StartFrameCapture`
- `IsFrameCapturing: pRENDERDOC_IsFrameCapturing`
- `EndFrameCapture: pRENDERDOC_EndFrameCapture`
- `TriggerMultiFrameCapture: pRENDERDOC_TriggerMultiFrameCapture`
- `SetCaptureFileComments: pRENDERDOC_SetCaptureFileComments`
- `DiscardFrameCapture: pRENDERDOC_DiscardFrameCapture`
- `ShowReplayUI: pRENDERDOC_ShowReplayUI`
- `SetCaptureTitle: pRENDERDOC_SetCaptureTitle`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## renderdoc_sys::RENDERDOC_API_1_6_0__bindgen_ty_1

*Union*

**Fields:**
- `Shutdown: pRENDERDOC_Shutdown`
- `RemoveHooks: pRENDERDOC_RemoveHooks`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## renderdoc_sys::RENDERDOC_API_1_6_0__bindgen_ty_2

*Union*

**Fields:**
- `SetLogFilePathTemplate: pRENDERDOC_SetLogFilePathTemplate`
- `SetCaptureFilePathTemplate: pRENDERDOC_SetCaptureFilePathTemplate`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## renderdoc_sys::RENDERDOC_API_1_6_0__bindgen_ty_3

*Union*

**Fields:**
- `GetLogFilePathTemplate: pRENDERDOC_GetLogFilePathTemplate`
- `GetCaptureFilePathTemplate: pRENDERDOC_GetCaptureFilePathTemplate`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## renderdoc_sys::RENDERDOC_API_1_6_0__bindgen_ty_4

*Union*

**Fields:**
- `IsRemoteAccessConnected: pRENDERDOC_IsRemoteAccessConnected`
- `IsTargetControlConnected: pRENDERDOC_IsTargetControlConnected`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## renderdoc_sys::RENDERDOC_CaptureOption

*Type Alias*: `::std::os::raw::c_uint`



## renderdoc_sys::RENDERDOC_DevicePointer

*Type Alias*: `*mut ::std::os::raw::c_void`



## renderdoc_sys::RENDERDOC_InputButton

*Type Alias*: `::std::os::raw::c_uint`



## renderdoc_sys::RENDERDOC_OverlayBits

*Type Alias*: `::std::os::raw::c_uint`



## renderdoc_sys::RENDERDOC_Version

*Type Alias*: `::std::os::raw::c_uint`



## renderdoc_sys::RENDERDOC_WindowHandle

*Type Alias*: `*mut ::std::os::raw::c_void`



## renderdoc_sys::eRENDERDOC_API_Version_1_0_0

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_0_1

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_0_2

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_1_0

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_1_1

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_1_2

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_2_0

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_3_0

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_4_0

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_4_1

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_4_2

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_5_0

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_API_Version_1_6_0

*Constant*: `RENDERDOC_Version`



## renderdoc_sys::eRENDERDOC_Key_0

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_1

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_2

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_3

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_4

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_5

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_6

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_7

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_8

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_9

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_A

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_B

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Backspace

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_C

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_D

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Delete

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Divide

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_E

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_End

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F1

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F10

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F11

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F12

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F2

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F3

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F4

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F5

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F6

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F7

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F8

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_F9

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_G

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_H

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Home

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_I

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Insert

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_J

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_K

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_L

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_M

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Max

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Multiply

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_N

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_NonPrintable

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_O

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_P

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_PageDn

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_PageUp

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Pause

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Plus

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_PrtScrn

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Q

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_R

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_S

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Subtract

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_T

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Tab

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_U

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_V

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_W

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_X

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Y

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Key_Z

*Constant*: `RENDERDOC_InputButton`



## renderdoc_sys::eRENDERDOC_Option_APIValidation

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_AllowFullscreen

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_AllowUnsupportedVendorExtensions

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_AllowVSync

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_CaptureAllCmdLists

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_CaptureCallstacks

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_CaptureCallstacksOnlyActions

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_CaptureCallstacksOnlyDraws

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_DebugDeviceMode

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_DebugOutputMute

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_DelayForDebugger

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_HookIntoChildren

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_RefAllResources

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_SaveAllInitials

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_SoftMemoryLimit

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_VerifyBufferAccess

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Option_VerifyMapWrites

*Constant*: `RENDERDOC_CaptureOption`



## renderdoc_sys::eRENDERDOC_Overlay_All

*Constant*: `RENDERDOC_OverlayBits`



## renderdoc_sys::eRENDERDOC_Overlay_CaptureList

*Constant*: `RENDERDOC_OverlayBits`



## renderdoc_sys::eRENDERDOC_Overlay_Default

*Constant*: `RENDERDOC_OverlayBits`



## renderdoc_sys::eRENDERDOC_Overlay_Enabled

*Constant*: `RENDERDOC_OverlayBits`



## renderdoc_sys::eRENDERDOC_Overlay_FrameNumber

*Constant*: `RENDERDOC_OverlayBits`



## renderdoc_sys::eRENDERDOC_Overlay_FrameRate

*Constant*: `RENDERDOC_OverlayBits`



## renderdoc_sys::eRENDERDOC_Overlay_None

*Constant*: `RENDERDOC_OverlayBits`



## renderdoc_sys::pRENDERDOC_DiscardFrameCapture

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_EndFrameCapture

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_GetAPI

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_GetAPIVersion

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_GetCapture

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_GetCaptureFilePathTemplate

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_GetCaptureOptionF32

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_GetCaptureOptionU32

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_GetLogFilePathTemplate

*Type Alias*: `pRENDERDOC_GetCaptureFilePathTemplate`



## renderdoc_sys::pRENDERDOC_GetNumCaptures

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_GetOverlayBits

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_IsFrameCapturing

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_IsRemoteAccessConnected

*Type Alias*: `pRENDERDOC_IsTargetControlConnected`



## renderdoc_sys::pRENDERDOC_IsTargetControlConnected

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_LaunchReplayUI

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_MaskOverlayBits

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_RemoveHooks

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetActiveWindow

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetCaptureFileComments

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetCaptureFilePathTemplate

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetCaptureKeys

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetCaptureOptionF32

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetCaptureOptionU32

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetCaptureTitle

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetFocusToggleKeys

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_SetLogFilePathTemplate

*Type Alias*: `pRENDERDOC_SetCaptureFilePathTemplate`



## renderdoc_sys::pRENDERDOC_ShowReplayUI

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_Shutdown

*Type Alias*: `pRENDERDOC_RemoveHooks`



## renderdoc_sys::pRENDERDOC_StartFrameCapture

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_TriggerCapture

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_TriggerMultiFrameCapture

*Type Alias*: `::std::option::Option<fn(...)>`



## renderdoc_sys::pRENDERDOC_UnloadCrashHandler

*Type Alias*: `::std::option::Option<fn(...)>`



