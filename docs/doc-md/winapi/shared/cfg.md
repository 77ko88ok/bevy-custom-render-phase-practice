**winapi > shared > cfg**

# Module: shared::cfg

## Contents

**Constants**

- [`CM_PROB_BIOS_TABLE`](#cm_prob_bios_table)
- [`CM_PROB_BOOT_CONFIG_CONFLICT`](#cm_prob_boot_config_conflict)
- [`CM_PROB_CANT_SHARE_IRQ`](#cm_prob_cant_share_irq)
- [`CM_PROB_DEVICE_NOT_THERE`](#cm_prob_device_not_there)
- [`CM_PROB_DEVLOADER_FAILED`](#cm_prob_devloader_failed)
- [`CM_PROB_DEVLOADER_NOT_FOUND`](#cm_prob_devloader_not_found)
- [`CM_PROB_DEVLOADER_NOT_READY`](#cm_prob_devloader_not_ready)
- [`CM_PROB_DISABLED`](#cm_prob_disabled)
- [`CM_PROB_DISABLED_SERVICE`](#cm_prob_disabled_service)
- [`CM_PROB_DRIVER_BLOCKED`](#cm_prob_driver_blocked)
- [`CM_PROB_DRIVER_FAILED_LOAD`](#cm_prob_driver_failed_load)
- [`CM_PROB_DRIVER_FAILED_PRIOR_UNLOAD`](#cm_prob_driver_failed_prior_unload)
- [`CM_PROB_DRIVER_SERVICE_KEY_INVALID`](#cm_prob_driver_service_key_invalid)
- [`CM_PROB_DUPLICATE_DEVICE`](#cm_prob_duplicate_device)
- [`CM_PROB_ENTRY_IS_WRONG_TYPE`](#cm_prob_entry_is_wrong_type)
- [`CM_PROB_FAILED_ADD`](#cm_prob_failed_add)
- [`CM_PROB_FAILED_DRIVER_ENTRY`](#cm_prob_failed_driver_entry)
- [`CM_PROB_FAILED_FILTER`](#cm_prob_failed_filter)
- [`CM_PROB_FAILED_INSTALL`](#cm_prob_failed_install)
- [`CM_PROB_FAILED_POST_START`](#cm_prob_failed_post_start)
- [`CM_PROB_FAILED_START`](#cm_prob_failed_start)
- [`CM_PROB_HALTED`](#cm_prob_halted)
- [`CM_PROB_HARDWARE_DISABLED`](#cm_prob_hardware_disabled)
- [`CM_PROB_HELD_FOR_EJECT`](#cm_prob_held_for_eject)
- [`CM_PROB_INVALID_DATA`](#cm_prob_invalid_data)
- [`CM_PROB_IRQ_TRANSLATION_FAILED`](#cm_prob_irq_translation_failed)
- [`CM_PROB_LACKED_ARBITRATOR`](#cm_prob_lacked_arbitrator)
- [`CM_PROB_LEGACY_SERVICE_NO_DEVICES`](#cm_prob_legacy_service_no_devices)
- [`CM_PROB_LIAR`](#cm_prob_liar)
- [`CM_PROB_MOVED`](#cm_prob_moved)
- [`CM_PROB_NEED_RESTART`](#cm_prob_need_restart)
- [`CM_PROB_NORMAL_CONFLICT`](#cm_prob_normal_conflict)
- [`CM_PROB_NOT_CONFIGURED`](#cm_prob_not_configured)
- [`CM_PROB_NOT_VERIFIED`](#cm_prob_not_verified)
- [`CM_PROB_NO_SOFTCONFIG`](#cm_prob_no_softconfig)
- [`CM_PROB_NO_VALID_LOG_CONF`](#cm_prob_no_valid_log_conf)
- [`CM_PROB_OUT_OF_MEMORY`](#cm_prob_out_of_memory)
- [`CM_PROB_PARTIAL_LOG_CONF`](#cm_prob_partial_log_conf)
- [`CM_PROB_PHANTOM`](#cm_prob_phantom)
- [`CM_PROB_REENUMERATION`](#cm_prob_reenumeration)
- [`CM_PROB_REGISTRY`](#cm_prob_registry)
- [`CM_PROB_REGISTRY_TOO_LARGE`](#cm_prob_registry_too_large)
- [`CM_PROB_REINSTALL`](#cm_prob_reinstall)
- [`CM_PROB_SETPROPERTIES_FAILED`](#cm_prob_setproperties_failed)
- [`CM_PROB_SYSTEM_SHUTDOWN`](#cm_prob_system_shutdown)
- [`CM_PROB_TOO_EARLY`](#cm_prob_too_early)
- [`CM_PROB_TRANSLATION_FAILED`](#cm_prob_translation_failed)
- [`CM_PROB_UNKNOWN_RESOURCE`](#cm_prob_unknown_resource)
- [`CM_PROB_UNSIGNED_DRIVER`](#cm_prob_unsigned_driver)
- [`CM_PROB_USED_BY_DEBUGGER`](#cm_prob_used_by_debugger)
- [`CM_PROB_VXDLDR`](#cm_prob_vxdldr)
- [`CM_PROB_WAITING_ON_DEPENDENCY`](#cm_prob_waiting_on_dependency)
- [`CM_PROB_WILL_BE_REMOVED`](#cm_prob_will_be_removed)
- [`DN_APM_DRIVER`](#dn_apm_driver)
- [`DN_APM_ENUMERATOR`](#dn_apm_enumerator)
- [`DN_ARM_WAKEUP`](#dn_arm_wakeup)
- [`DN_BAD_PARTIAL`](#dn_bad_partial)
- [`DN_BOOT_LOG_PROB`](#dn_boot_log_prob)
- [`DN_CHANGEABLE_FLAGS`](#dn_changeable_flags)
- [`DN_CHILD_WITH_INVALID_ID`](#dn_child_with_invalid_id)
- [`DN_DEVICE_DISCONNECTED`](#dn_device_disconnected)
- [`DN_DISABLEABLE`](#dn_disableable)
- [`DN_DRIVER_BLOCKED`](#dn_driver_blocked)
- [`DN_DRIVER_LOADED`](#dn_driver_loaded)
- [`DN_ENUM_LOADED`](#dn_enum_loaded)
- [`DN_FILTERED`](#dn_filtered)
- [`DN_HARDWARE_ENUM`](#dn_hardware_enum)
- [`DN_HAS_MARK`](#dn_has_mark)
- [`DN_HAS_PROBLEM`](#dn_has_problem)
- [`DN_LEGACY_DRIVER`](#dn_legacy_driver)
- [`DN_LIAR`](#dn_liar)
- [`DN_MANUAL`](#dn_manual)
- [`DN_MF_CHILD`](#dn_mf_child)
- [`DN_MF_PARENT`](#dn_mf_parent)
- [`DN_MOVED`](#dn_moved)
- [`DN_NEEDS_LOCKING`](#dn_needs_locking)
- [`DN_NEED_RESTART`](#dn_need_restart)
- [`DN_NEED_TO_ENUM`](#dn_need_to_enum)
- [`DN_NOT_FIRST_TIME`](#dn_not_first_time)
- [`DN_NOT_FIRST_TIMEE`](#dn_not_first_timee)
- [`DN_NO_SHOW_IN_DM`](#dn_no_show_in_dm)
- [`DN_NT_DRIVER`](#dn_nt_driver)
- [`DN_NT_ENUMERATOR`](#dn_nt_enumerator)
- [`DN_PRIVATE_PROBLEM`](#dn_private_problem)
- [`DN_REBAL_CANDIDATE`](#dn_rebal_candidate)
- [`DN_REMOVABLE`](#dn_removable)
- [`DN_ROOT_ENUMERATED`](#dn_root_enumerated)
- [`DN_SILENT_INSTALL`](#dn_silent_install)
- [`DN_STARTED`](#dn_started)
- [`DN_STOP_FREE_RES`](#dn_stop_free_res)
- [`DN_WILL_BE_REMOVED`](#dn_will_be_removed)
- [`LCPRI_BOOTCONFIG`](#lcpri_bootconfig)
- [`LCPRI_DESIRED`](#lcpri_desired)
- [`LCPRI_DISABLED`](#lcpri_disabled)
- [`LCPRI_FORCECONFIG`](#lcpri_forceconfig)
- [`LCPRI_HARDRECONFIG`](#lcpri_hardreconfig)
- [`LCPRI_HARDWIRED`](#lcpri_hardwired)
- [`LCPRI_IMPOSSIBLE`](#lcpri_impossible)
- [`LCPRI_LASTBESTCONFIG`](#lcpri_lastbestconfig)
- [`LCPRI_LASTSOFTCONFIG`](#lcpri_lastsoftconfig)
- [`LCPRI_NORMAL`](#lcpri_normal)
- [`LCPRI_POWEROFF`](#lcpri_poweroff)
- [`LCPRI_REBOOT`](#lcpri_reboot)
- [`LCPRI_RESTART`](#lcpri_restart)
- [`LCPRI_SUBOPTIMAL`](#lcpri_suboptimal)
- [`MAX_LCPRI`](#max_lcpri)
- [`NUM_CM_PROB_V1`](#num_cm_prob_v1)
- [`NUM_CM_PROB_V2`](#num_cm_prob_v2)
- [`NUM_CM_PROB_V3`](#num_cm_prob_v3)
- [`NUM_CM_PROB_V4`](#num_cm_prob_v4)
- [`NUM_CM_PROB_V5`](#num_cm_prob_v5)
- [`NUM_CM_PROB_V6`](#num_cm_prob_v6)
- [`PNP_VetoDevice`](#pnp_vetodevice)
- [`PNP_VetoDriver`](#pnp_vetodriver)
- [`PNP_VetoIllegalDeviceRequest`](#pnp_vetoillegaldevicerequest)
- [`PNP_VetoInsufficientPower`](#pnp_vetoinsufficientpower)
- [`PNP_VetoInsufficientRights`](#pnp_vetoinsufficientrights)
- [`PNP_VetoLegacyDevice`](#pnp_vetolegacydevice)
- [`PNP_VetoLegacyDriver`](#pnp_vetolegacydriver)
- [`PNP_VetoNonDisableable`](#pnp_vetonondisableable)
- [`PNP_VetoOutstandingOpen`](#pnp_vetooutstandingopen)
- [`PNP_VetoPendingClose`](#pnp_vetopendingclose)
- [`PNP_VetoTypeUnknown`](#pnp_vetotypeunknown)
- [`PNP_VetoWindowsApp`](#pnp_vetowindowsapp)
- [`PNP_VetoWindowsService`](#pnp_vetowindowsservice)

**Type Aliases**

- [`PNP_VETO_TYPE`](#pnp_veto_type)
- [`PPNP_VETO_TYPE`](#ppnp_veto_type)

---

## winapi::shared::cfg::CM_PROB_BIOS_TABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_BOOT_CONFIG_CONFLICT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_CANT_SHARE_IRQ

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DEVICE_NOT_THERE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DEVLOADER_FAILED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DEVLOADER_NOT_FOUND

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DEVLOADER_NOT_READY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DISABLED_SERVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DRIVER_BLOCKED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DRIVER_FAILED_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DRIVER_FAILED_PRIOR_UNLOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DRIVER_SERVICE_KEY_INVALID

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_DUPLICATE_DEVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_ENTRY_IS_WRONG_TYPE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_FAILED_ADD

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_FAILED_DRIVER_ENTRY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_FAILED_FILTER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_FAILED_INSTALL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_FAILED_POST_START

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_FAILED_START

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_HALTED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_HARDWARE_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_HELD_FOR_EJECT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_INVALID_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_IRQ_TRANSLATION_FAILED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_LACKED_ARBITRATOR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_LEGACY_SERVICE_NO_DEVICES

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_LIAR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_MOVED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_NEED_RESTART

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_NORMAL_CONFLICT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_NOT_CONFIGURED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_NOT_VERIFIED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_NO_SOFTCONFIG

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_NO_VALID_LOG_CONF

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_OUT_OF_MEMORY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_PARTIAL_LOG_CONF

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_PHANTOM

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_REENUMERATION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_REGISTRY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_REGISTRY_TOO_LARGE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_REINSTALL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_SETPROPERTIES_FAILED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_SYSTEM_SHUTDOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_TOO_EARLY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_TRANSLATION_FAILED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_UNKNOWN_RESOURCE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_UNSIGNED_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_USED_BY_DEBUGGER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_VXDLDR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_WAITING_ON_DEPENDENCY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::CM_PROB_WILL_BE_REMOVED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_APM_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_APM_ENUMERATOR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_ARM_WAKEUP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_BAD_PARTIAL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_BOOT_LOG_PROB

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_CHANGEABLE_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_CHILD_WITH_INVALID_ID

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_DEVICE_DISCONNECTED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_DISABLEABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_DRIVER_BLOCKED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_DRIVER_LOADED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_ENUM_LOADED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_FILTERED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_HARDWARE_ENUM

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_HAS_MARK

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_HAS_PROBLEM

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_LEGACY_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_LIAR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_MANUAL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_MF_CHILD

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_MF_PARENT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_MOVED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_NEEDS_LOCKING

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_NEED_RESTART

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_NEED_TO_ENUM

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_NOT_FIRST_TIME

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_NOT_FIRST_TIMEE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_NO_SHOW_IN_DM

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_NT_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_NT_ENUMERATOR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_PRIVATE_PROBLEM

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_REBAL_CANDIDATE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_REMOVABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_ROOT_ENUMERATED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_SILENT_INSTALL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_STARTED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_STOP_FREE_RES

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::DN_WILL_BE_REMOVED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::LCPRI_BOOTCONFIG

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_DESIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_DISABLED

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_FORCECONFIG

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_HARDRECONFIG

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_HARDWIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_IMPOSSIBLE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_LASTBESTCONFIG

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_LASTSOFTCONFIG

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_NORMAL

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_POWEROFF

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_REBOOT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_RESTART

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::LCPRI_SUBOPTIMAL

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::MAX_LCPRI

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::cfg::NUM_CM_PROB_V1

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::NUM_CM_PROB_V2

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::NUM_CM_PROB_V3

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::NUM_CM_PROB_V4

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::NUM_CM_PROB_V5

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::NUM_CM_PROB_V6

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::cfg::PNP_VETO_TYPE

*Type Alias*: `u32`



## winapi::shared::cfg::PNP_VetoDevice

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoDriver

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoIllegalDeviceRequest

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoInsufficientPower

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoInsufficientRights

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoLegacyDevice

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoLegacyDriver

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoNonDisableable

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoOutstandingOpen

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoPendingClose

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoTypeUnknown

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoWindowsApp

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PNP_VetoWindowsService

*Constant*: `PNP_VETO_TYPE`



## winapi::shared::cfg::PPNP_VETO_TYPE

*Type Alias*: `*mut PNP_VETO_TYPE`



