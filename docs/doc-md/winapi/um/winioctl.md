**winapi > um > winioctl**

# Module: um::winioctl

## Contents

**Structs**

- [`CREATE_DISK`](#create_disk)
- [`CREATE_DISK_GPT`](#create_disk_gpt)
- [`CREATE_DISK_MBR`](#create_disk_mbr)
- [`CREATE_DISK_u`](#create_disk_u)
- [`DEVICE_TRIM_DESCRIPTOR`](#device_trim_descriptor)
- [`DISK_EXTENT`](#disk_extent)
- [`DISK_GEOMETRY`](#disk_geometry)
- [`DISK_GEOMETRY_EX`](#disk_geometry_ex)
- [`DISK_PERFORMANCE`](#disk_performance)
- [`DRIVE_LAYOUT_INFORMATION`](#drive_layout_information)
- [`DRIVE_LAYOUT_INFORMATION_EX`](#drive_layout_information_ex)
- [`DRIVE_LAYOUT_INFORMATION_EX_u`](#drive_layout_information_ex_u)
- [`DRIVE_LAYOUT_INFORMATION_GPT`](#drive_layout_information_gpt)
- [`DRIVE_LAYOUT_INFORMATION_MBR`](#drive_layout_information_mbr)
- [`FSCTL_QUERY_FAT_BPB_BUFFER`](#fsctl_query_fat_bpb_buffer)
- [`GET_LENGTH_INFORMATION`](#get_length_information)
- [`MOVE_FILE_DATA`](#move_file_data)
- [`MOVE_FILE_RECORD_DATA`](#move_file_record_data)
- [`NTFS_EXTENDED_VOLUME_DATA`](#ntfs_extended_volume_data)
- [`NTFS_FILE_RECORD_INPUT_BUFFER`](#ntfs_file_record_input_buffer)
- [`NTFS_FILE_RECORD_OUTPUT_BUFFER`](#ntfs_file_record_output_buffer)
- [`NTFS_VOLUME_DATA_BUFFER`](#ntfs_volume_data_buffer)
- [`PARTITION_INFORMATION`](#partition_information)
- [`PARTITION_INFORMATION_EX`](#partition_information_ex)
- [`PARTITION_INFORMATION_EX_u`](#partition_information_ex_u)
- [`PARTITION_INFORMATION_GPT`](#partition_information_gpt)
- [`PARTITION_INFORMATION_MBR`](#partition_information_mbr)
- [`PATHNAME_BUFFER`](#pathname_buffer)
- [`REASSIGN_BLOCKS`](#reassign_blocks)
- [`REASSIGN_BLOCKS_EX`](#reassign_blocks_ex)
- [`REFS_VOLUME_DATA_BUFFER`](#refs_volume_data_buffer)
- [`RETRIEVAL_POINTERS_BUFFER`](#retrieval_pointers_buffer)
- [`RETRIEVAL_POINTERS_BUFFER_INTERNAL`](#retrieval_pointers_buffer_internal)
- [`SET_PARTITION_INFORMATION`](#set_partition_information)
- [`SET_PARTITION_INFORMATION_EX`](#set_partition_information_ex)
- [`SET_PARTITION_INFORMATION_EX_u`](#set_partition_information_ex_u)
- [`STARTING_LCN_INPUT_BUFFER`](#starting_lcn_input_buffer)
- [`STARTING_VCN_INPUT_BUFFER`](#starting_vcn_input_buffer)
- [`STORAGE_DEVICE_NUMBER`](#storage_device_number)
- [`STORAGE_DEVICE_NUMBERS`](#storage_device_numbers)
- [`STORAGE_PROPERTY_QUERY`](#storage_property_query)
- [`VERIFY_INFORMATION`](#verify_information)
- [`VOLUME_BITMAP_BUFFER`](#volume_bitmap_buffer)
- [`VOLUME_DISK_EXTENTS`](#volume_disk_extents)

**Functions**

- [`CTL_CODE`](#ctl_code)

**Constants**

- [`DEVPKEY_Storage_Portable`](#devpkey_storage_portable)
- [`DEVPKEY_Storage_Removable_Media`](#devpkey_storage_removable_media)
- [`DEVPKEY_Storage_System_Critical`](#devpkey_storage_system_critical)
- [`F3_120M_512`](#f3_120m_512)
- [`F3_128Mb_512`](#f3_128mb_512)
- [`F3_1Pt23_1024`](#f3_1pt23_1024)
- [`F3_1Pt2_512`](#f3_1pt2_512)
- [`F3_1Pt44_512`](#f3_1pt44_512)
- [`F3_200Mb_512`](#f3_200mb_512)
- [`F3_20Pt8_512`](#f3_20pt8_512)
- [`F3_230Mb_512`](#f3_230mb_512)
- [`F3_240M_512`](#f3_240m_512)
- [`F3_2Pt88_512`](#f3_2pt88_512)
- [`F3_32M_512`](#f3_32m_512)
- [`F3_640_512`](#f3_640_512)
- [`F3_720_512`](#f3_720_512)
- [`F5_160_512`](#f5_160_512)
- [`F5_180_512`](#f5_180_512)
- [`F5_1Pt23_1024`](#f5_1pt23_1024)
- [`F5_1Pt2_512`](#f5_1pt2_512)
- [`F5_320_1024`](#f5_320_1024)
- [`F5_320_512`](#f5_320_512)
- [`F5_360_512`](#f5_360_512)
- [`F5_640_512`](#f5_640_512)
- [`F5_720_512`](#f5_720_512)
- [`F8_256_128`](#f8_256_128)
- [`FILE_ANY_ACCESS`](#file_any_access)
- [`FILE_DEVICE_8042_PORT`](#file_device_8042_port)
- [`FILE_DEVICE_ACPI`](#file_device_acpi)
- [`FILE_DEVICE_BATTERY`](#file_device_battery)
- [`FILE_DEVICE_BEEP`](#file_device_beep)
- [`FILE_DEVICE_BIOMETRIC`](#file_device_biometric)
- [`FILE_DEVICE_BLUETOOTH`](#file_device_bluetooth)
- [`FILE_DEVICE_BUS_EXTENDER`](#file_device_bus_extender)
- [`FILE_DEVICE_CD_ROM`](#file_device_cd_rom)
- [`FILE_DEVICE_CD_ROM_FILE_SYSTEM`](#file_device_cd_rom_file_system)
- [`FILE_DEVICE_CHANGER`](#file_device_changer)
- [`FILE_DEVICE_CONSOLE`](#file_device_console)
- [`FILE_DEVICE_CONTROLLER`](#file_device_controller)
- [`FILE_DEVICE_CRYPT_PROVIDER`](#file_device_crypt_provider)
- [`FILE_DEVICE_DATALINK`](#file_device_datalink)
- [`FILE_DEVICE_DEVAPI`](#file_device_devapi)
- [`FILE_DEVICE_DFS`](#file_device_dfs)
- [`FILE_DEVICE_DFS_FILE_SYSTEM`](#file_device_dfs_file_system)
- [`FILE_DEVICE_DFS_VOLUME`](#file_device_dfs_volume)
- [`FILE_DEVICE_DISK`](#file_device_disk)
- [`FILE_DEVICE_DISK_FILE_SYSTEM`](#file_device_disk_file_system)
- [`FILE_DEVICE_DVD`](#file_device_dvd)
- [`FILE_DEVICE_EHSTOR`](#file_device_ehstor)
- [`FILE_DEVICE_FILE_SYSTEM`](#file_device_file_system)
- [`FILE_DEVICE_FIPS`](#file_device_fips)
- [`FILE_DEVICE_FULLSCREEN_VIDEO`](#file_device_fullscreen_video)
- [`FILE_DEVICE_GPIO`](#file_device_gpio)
- [`FILE_DEVICE_INFINIBAND`](#file_device_infiniband)
- [`FILE_DEVICE_INPORT_PORT`](#file_device_inport_port)
- [`FILE_DEVICE_KEYBOARD`](#file_device_keyboard)
- [`FILE_DEVICE_KS`](#file_device_ks)
- [`FILE_DEVICE_KSEC`](#file_device_ksec)
- [`FILE_DEVICE_MAILSLOT`](#file_device_mailslot)
- [`FILE_DEVICE_MASS_STORAGE`](#file_device_mass_storage)
- [`FILE_DEVICE_MIDI_IN`](#file_device_midi_in)
- [`FILE_DEVICE_MIDI_OUT`](#file_device_midi_out)
- [`FILE_DEVICE_MODEM`](#file_device_modem)
- [`FILE_DEVICE_MOUSE`](#file_device_mouse)
- [`FILE_DEVICE_MT_COMPOSITE`](#file_device_mt_composite)
- [`FILE_DEVICE_MT_TRANSPORT`](#file_device_mt_transport)
- [`FILE_DEVICE_MULTI_UNC_PROVIDER`](#file_device_multi_unc_provider)
- [`FILE_DEVICE_NAMED_PIPE`](#file_device_named_pipe)
- [`FILE_DEVICE_NETWORK`](#file_device_network)
- [`FILE_DEVICE_NETWORK_BROWSER`](#file_device_network_browser)
- [`FILE_DEVICE_NETWORK_FILE_SYSTEM`](#file_device_network_file_system)
- [`FILE_DEVICE_NETWORK_REDIRECTOR`](#file_device_network_redirector)
- [`FILE_DEVICE_NFP`](#file_device_nfp)
- [`FILE_DEVICE_NULL`](#file_device_null)
- [`FILE_DEVICE_PARALLEL_PORT`](#file_device_parallel_port)
- [`FILE_DEVICE_PHYSICAL_NETCARD`](#file_device_physical_netcard)
- [`FILE_DEVICE_PMI`](#file_device_pmi)
- [`FILE_DEVICE_POINT_OF_SERVICE`](#file_device_point_of_service)
- [`FILE_DEVICE_PRINTER`](#file_device_printer)
- [`FILE_DEVICE_SCANNER`](#file_device_scanner)
- [`FILE_DEVICE_SCREEN`](#file_device_screen)
- [`FILE_DEVICE_SERENUM`](#file_device_serenum)
- [`FILE_DEVICE_SERIAL_MOUSE_PORT`](#file_device_serial_mouse_port)
- [`FILE_DEVICE_SERIAL_PORT`](#file_device_serial_port)
- [`FILE_DEVICE_SMARTCARD`](#file_device_smartcard)
- [`FILE_DEVICE_SMB`](#file_device_smb)
- [`FILE_DEVICE_SOUND`](#file_device_sound)
- [`FILE_DEVICE_STORAGE_REPLICATION`](#file_device_storage_replication)
- [`FILE_DEVICE_STREAMS`](#file_device_streams)
- [`FILE_DEVICE_SYSENV`](#file_device_sysenv)
- [`FILE_DEVICE_TAPE`](#file_device_tape)
- [`FILE_DEVICE_TAPE_FILE_SYSTEM`](#file_device_tape_file_system)
- [`FILE_DEVICE_TERMSRV`](#file_device_termsrv)
- [`FILE_DEVICE_TRANSPORT`](#file_device_transport)
- [`FILE_DEVICE_TRUST_ENV`](#file_device_trust_env)
- [`FILE_DEVICE_UCM`](#file_device_ucm)
- [`FILE_DEVICE_UCMTCPCI`](#file_device_ucmtcpci)
- [`FILE_DEVICE_UNKNOWN`](#file_device_unknown)
- [`FILE_DEVICE_USBEX`](#file_device_usbex)
- [`FILE_DEVICE_VDM`](#file_device_vdm)
- [`FILE_DEVICE_VIDEO`](#file_device_video)
- [`FILE_DEVICE_VIRTUAL_BLOCK`](#file_device_virtual_block)
- [`FILE_DEVICE_VIRTUAL_DISK`](#file_device_virtual_disk)
- [`FILE_DEVICE_VMBUS`](#file_device_vmbus)
- [`FILE_DEVICE_WAVE_IN`](#file_device_wave_in)
- [`FILE_DEVICE_WAVE_OUT`](#file_device_wave_out)
- [`FILE_DEVICE_WPD`](#file_device_wpd)
- [`FILE_READ_ACCESS`](#file_read_access)
- [`FILE_SPECIAL_ACCESS`](#file_special_access)
- [`FILE_WRITE_ACCESS`](#file_write_access)
- [`FSCTL_ADD_OVERLAY`](#fsctl_add_overlay)
- [`FSCTL_ADVANCE_FILE_ID`](#fsctl_advance_file_id)
- [`FSCTL_ALLOW_EXTENDED_DASD_IO`](#fsctl_allow_extended_dasd_io)
- [`FSCTL_CORRUPTION_HANDLING`](#fsctl_corruption_handling)
- [`FSCTL_CREATE_OR_GET_OBJECT_ID`](#fsctl_create_or_get_object_id)
- [`FSCTL_CREATE_USN_JOURNAL`](#fsctl_create_usn_journal)
- [`FSCTL_CSC_INTERNAL`](#fsctl_csc_internal)
- [`FSCTL_CSV_CONTROL`](#fsctl_csv_control)
- [`FSCTL_CSV_GET_VOLUME_NAME_FOR_VOLUME_MOUNT_POINT`](#fsctl_csv_get_volume_name_for_volume_mount_point)
- [`FSCTL_CSV_GET_VOLUME_PATH_NAME`](#fsctl_csv_get_volume_path_name)
- [`FSCTL_CSV_GET_VOLUME_PATH_NAMES_FOR_VOLUME_NAME`](#fsctl_csv_get_volume_path_names_for_volume_name)
- [`FSCTL_CSV_H_BREAKING_SYNC_TUNNEL_REQUEST`](#fsctl_csv_h_breaking_sync_tunnel_request)
- [`FSCTL_CSV_INTERNAL`](#fsctl_csv_internal)
- [`FSCTL_CSV_MGMT_LOCK`](#fsctl_csv_mgmt_lock)
- [`FSCTL_CSV_QUERY_DOWN_LEVEL_FILE_SYSTEM_CHARACTERISTICS`](#fsctl_csv_query_down_level_file_system_characteristics)
- [`FSCTL_CSV_QUERY_VETO_FILE_DIRECT_IO`](#fsctl_csv_query_veto_file_direct_io)
- [`FSCTL_CSV_SYNC_TUNNEL_REQUEST`](#fsctl_csv_sync_tunnel_request)
- [`FSCTL_CSV_TUNNEL_REQUEST`](#fsctl_csv_tunnel_request)
- [`FSCTL_DEDUP_FILE`](#fsctl_dedup_file)
- [`FSCTL_DEDUP_QUERY_FILE_HASHES`](#fsctl_dedup_query_file_hashes)
- [`FSCTL_DEDUP_QUERY_RANGE_STATE`](#fsctl_dedup_query_range_state)
- [`FSCTL_DEDUP_QUERY_REPARSE_INFO`](#fsctl_dedup_query_reparse_info)
- [`FSCTL_DELETE_EXTERNAL_BACKING`](#fsctl_delete_external_backing)
- [`FSCTL_DELETE_OBJECT_ID`](#fsctl_delete_object_id)
- [`FSCTL_DELETE_REPARSE_POINT`](#fsctl_delete_reparse_point)
- [`FSCTL_DELETE_USN_JOURNAL`](#fsctl_delete_usn_journal)
- [`FSCTL_DFSR_SET_GHOST_HANDLE_STATE`](#fsctl_dfsr_set_ghost_handle_state)
- [`FSCTL_DISABLE_LOCAL_BUFFERING`](#fsctl_disable_local_buffering)
- [`FSCTL_DISMOUNT_VOLUME`](#fsctl_dismount_volume)
- [`FSCTL_ENABLE_UPGRADE`](#fsctl_enable_upgrade)
- [`FSCTL_ENCRYPTION_FSCTL_IO`](#fsctl_encryption_fsctl_io)
- [`FSCTL_ENUM_EXTERNAL_BACKING`](#fsctl_enum_external_backing)
- [`FSCTL_ENUM_OVERLAY`](#fsctl_enum_overlay)
- [`FSCTL_ENUM_USN_DATA`](#fsctl_enum_usn_data)
- [`FSCTL_EXTEND_VOLUME`](#fsctl_extend_volume)
- [`FSCTL_FILESYSTEM_GET_STATISTICS`](#fsctl_filesystem_get_statistics)
- [`FSCTL_FILE_LEVEL_TRIM`](#fsctl_file_level_trim)
- [`FSCTL_FILE_PREFETCH`](#fsctl_file_prefetch)
- [`FSCTL_FILE_TYPE_NOTIFICATION`](#fsctl_file_type_notification)
- [`FSCTL_FIND_FILES_BY_SID`](#fsctl_find_files_by_sid)
- [`FSCTL_GET_BOOT_AREA_INFO`](#fsctl_get_boot_area_info)
- [`FSCTL_GET_COMPRESSION`](#fsctl_get_compression)
- [`FSCTL_GET_EXTERNAL_BACKING`](#fsctl_get_external_backing)
- [`FSCTL_GET_INTEGRITY_INFORMATION`](#fsctl_get_integrity_information)
- [`FSCTL_GET_NTFS_FILE_RECORD`](#fsctl_get_ntfs_file_record)
- [`FSCTL_GET_NTFS_VOLUME_DATA`](#fsctl_get_ntfs_volume_data)
- [`FSCTL_GET_OBJECT_ID`](#fsctl_get_object_id)
- [`FSCTL_GET_REFS_VOLUME_DATA`](#fsctl_get_refs_volume_data)
- [`FSCTL_GET_REPAIR`](#fsctl_get_repair)
- [`FSCTL_GET_REPARSE_POINT`](#fsctl_get_reparse_point)
- [`FSCTL_GET_RETRIEVAL_POINTERS`](#fsctl_get_retrieval_pointers)
- [`FSCTL_GET_RETRIEVAL_POINTER_BASE`](#fsctl_get_retrieval_pointer_base)
- [`FSCTL_GET_VOLUME_BITMAP`](#fsctl_get_volume_bitmap)
- [`FSCTL_INITIATE_REPAIR`](#fsctl_initiate_repair)
- [`FSCTL_INVALIDATE_VOLUMES`](#fsctl_invalidate_volumes)
- [`FSCTL_IS_CSV_FILE`](#fsctl_is_csv_file)
- [`FSCTL_IS_FILE_ON_CSV_VOLUME`](#fsctl_is_file_on_csv_volume)
- [`FSCTL_IS_PATHNAME_VALID`](#fsctl_is_pathname_valid)
- [`FSCTL_IS_VOLUME_DIRTY`](#fsctl_is_volume_dirty)
- [`FSCTL_IS_VOLUME_MOUNTED`](#fsctl_is_volume_mounted)
- [`FSCTL_IS_VOLUME_OWNED_BYCSVFS`](#fsctl_is_volume_owned_bycsvfs)
- [`FSCTL_LOCK_VOLUME`](#fsctl_lock_volume)
- [`FSCTL_LOOKUP_STREAM_FROM_CLUSTER`](#fsctl_lookup_stream_from_cluster)
- [`FSCTL_MAKE_MEDIA_COMPATIBLE`](#fsctl_make_media_compatible)
- [`FSCTL_MARK_AS_SYSTEM_HIVE`](#fsctl_mark_as_system_hive)
- [`FSCTL_MARK_HANDLE`](#fsctl_mark_handle)
- [`FSCTL_MARK_VOLUME_DIRTY`](#fsctl_mark_volume_dirty)
- [`FSCTL_MOVE_FILE`](#fsctl_move_file)
- [`FSCTL_OFFLOAD_READ`](#fsctl_offload_read)
- [`FSCTL_OFFLOAD_WRITE`](#fsctl_offload_write)
- [`FSCTL_OPBATCH_ACK_CLOSE_PENDING`](#fsctl_opbatch_ack_close_pending)
- [`FSCTL_OPLOCK_BREAK_ACKNOWLEDGE`](#fsctl_oplock_break_acknowledge)
- [`FSCTL_OPLOCK_BREAK_ACK_NO_2`](#fsctl_oplock_break_ack_no_2)
- [`FSCTL_OPLOCK_BREAK_NOTIFY`](#fsctl_oplock_break_notify)
- [`FSCTL_QUERY_ALLOCATED_RANGES`](#fsctl_query_allocated_ranges)
- [`FSCTL_QUERY_DEPENDENT_VOLUME`](#fsctl_query_dependent_volume)
- [`FSCTL_QUERY_FAT_BPB`](#fsctl_query_fat_bpb)
- [`FSCTL_QUERY_FILE_LAYOUT`](#fsctl_query_file_layout)
- [`FSCTL_QUERY_FILE_REGIONS`](#fsctl_query_file_regions)
- [`FSCTL_QUERY_FILE_SYSTEM_RECOGNITION`](#fsctl_query_file_system_recognition)
- [`FSCTL_QUERY_ON_DISK_VOLUME_INFO`](#fsctl_query_on_disk_volume_info)
- [`FSCTL_QUERY_PAGEFILE_ENCRYPTION`](#fsctl_query_pagefile_encryption)
- [`FSCTL_QUERY_PERSISTENT_VOLUME_STATE`](#fsctl_query_persistent_volume_state)
- [`FSCTL_QUERY_REGION_INFO`](#fsctl_query_region_info)
- [`FSCTL_QUERY_RETRIEVAL_POINTERS`](#fsctl_query_retrieval_pointers)
- [`FSCTL_QUERY_SHARED_VIRTUAL_DISK_SUPPORT`](#fsctl_query_shared_virtual_disk_support)
- [`FSCTL_QUERY_SPARING_INFO`](#fsctl_query_sparing_info)
- [`FSCTL_QUERY_STORAGE_CLASSES`](#fsctl_query_storage_classes)
- [`FSCTL_QUERY_USN_JOURNAL`](#fsctl_query_usn_journal)
- [`FSCTL_READ_FILE_USN_DATA`](#fsctl_read_file_usn_data)
- [`FSCTL_READ_FROM_PLEX`](#fsctl_read_from_plex)
- [`FSCTL_READ_RAW_ENCRYPTED`](#fsctl_read_raw_encrypted)
- [`FSCTL_READ_USN_JOURNAL`](#fsctl_read_usn_journal)
- [`FSCTL_RECALL_FILE`](#fsctl_recall_file)
- [`FSCTL_REMOVE_OVERLAY`](#fsctl_remove_overlay)
- [`FSCTL_REPAIR_COPIES`](#fsctl_repair_copies)
- [`FSCTL_REQUEST_BATCH_OPLOCK`](#fsctl_request_batch_oplock)
- [`FSCTL_REQUEST_FILTER_OPLOCK`](#fsctl_request_filter_oplock)
- [`FSCTL_REQUEST_OPLOCK`](#fsctl_request_oplock)
- [`FSCTL_REQUEST_OPLOCK_LEVEL_1`](#fsctl_request_oplock_level_1)
- [`FSCTL_REQUEST_OPLOCK_LEVEL_2`](#fsctl_request_oplock_level_2)
- [`FSCTL_RESET_VOLUME_ALLOCATION_HINTS`](#fsctl_reset_volume_allocation_hints)
- [`FSCTL_RKF_INTERNAL`](#fsctl_rkf_internal)
- [`FSCTL_SCRUB_DATA`](#fsctl_scrub_data)
- [`FSCTL_SD_GLOBAL_CHANGE`](#fsctl_sd_global_change)
- [`FSCTL_SECURITY_ID_CHECK`](#fsctl_security_id_check)
- [`FSCTL_SET_BOOTLOADER_ACCESSED`](#fsctl_set_bootloader_accessed)
- [`FSCTL_SET_COMPRESSION`](#fsctl_set_compression)
- [`FSCTL_SET_DEFECT_MANAGEMENT`](#fsctl_set_defect_management)
- [`FSCTL_SET_ENCRYPTION`](#fsctl_set_encryption)
- [`FSCTL_SET_EXTERNAL_BACKING`](#fsctl_set_external_backing)
- [`FSCTL_SET_INTEGRITY_INFORMATION`](#fsctl_set_integrity_information)
- [`FSCTL_SET_OBJECT_ID`](#fsctl_set_object_id)
- [`FSCTL_SET_OBJECT_ID_EXTENDED`](#fsctl_set_object_id_extended)
- [`FSCTL_SET_PERSISTENT_VOLUME_STATE`](#fsctl_set_persistent_volume_state)
- [`FSCTL_SET_PURGE_FAILURE_MODE`](#fsctl_set_purge_failure_mode)
- [`FSCTL_SET_REPAIR`](#fsctl_set_repair)
- [`FSCTL_SET_REPARSE_POINT`](#fsctl_set_reparse_point)
- [`FSCTL_SET_SHORT_NAME_BEHAVIOR`](#fsctl_set_short_name_behavior)
- [`FSCTL_SET_SPARSE`](#fsctl_set_sparse)
- [`FSCTL_SET_VOLUME_COMPRESSION_STATE`](#fsctl_set_volume_compression_state)
- [`FSCTL_SET_ZERO_DATA`](#fsctl_set_zero_data)
- [`FSCTL_SET_ZERO_ON_DEALLOCATION`](#fsctl_set_zero_on_deallocation)
- [`FSCTL_SHRINK_VOLUME`](#fsctl_shrink_volume)
- [`FSCTL_SIS_COPYFILE`](#fsctl_sis_copyfile)
- [`FSCTL_SIS_LINK_FILES`](#fsctl_sis_link_files)
- [`FSCTL_SVHDX_SET_INITIATOR_INFORMATION`](#fsctl_svhdx_set_initiator_information)
- [`FSCTL_SVHDX_SYNC_TUNNEL_REQUEST`](#fsctl_svhdx_sync_tunnel_request)
- [`FSCTL_TXFS_CREATE_MINIVERSION`](#fsctl_txfs_create_miniversion)
- [`FSCTL_TXFS_CREATE_SECONDARY_RM`](#fsctl_txfs_create_secondary_rm)
- [`FSCTL_TXFS_GET_METADATA_INFO`](#fsctl_txfs_get_metadata_info)
- [`FSCTL_TXFS_GET_TRANSACTED_VERSION`](#fsctl_txfs_get_transacted_version)
- [`FSCTL_TXFS_LIST_TRANSACTIONS`](#fsctl_txfs_list_transactions)
- [`FSCTL_TXFS_LIST_TRANSACTION_LOCKED_FILES`](#fsctl_txfs_list_transaction_locked_files)
- [`FSCTL_TXFS_MODIFY_RM`](#fsctl_txfs_modify_rm)
- [`FSCTL_TXFS_QUERY_RM_INFORMATION`](#fsctl_txfs_query_rm_information)
- [`FSCTL_TXFS_READ_BACKUP_INFORMATION`](#fsctl_txfs_read_backup_information)
- [`FSCTL_TXFS_READ_BACKUP_INFORMATION2`](#fsctl_txfs_read_backup_information2)
- [`FSCTL_TXFS_ROLLFORWARD_REDO`](#fsctl_txfs_rollforward_redo)
- [`FSCTL_TXFS_ROLLFORWARD_UNDO`](#fsctl_txfs_rollforward_undo)
- [`FSCTL_TXFS_SAVEPOINT_INFORMATION`](#fsctl_txfs_savepoint_information)
- [`FSCTL_TXFS_SHUTDOWN_RM`](#fsctl_txfs_shutdown_rm)
- [`FSCTL_TXFS_START_RM`](#fsctl_txfs_start_rm)
- [`FSCTL_TXFS_TRANSACTION_ACTIVE`](#fsctl_txfs_transaction_active)
- [`FSCTL_TXFS_WRITE_BACKUP_INFORMATION`](#fsctl_txfs_write_backup_information)
- [`FSCTL_TXFS_WRITE_BACKUP_INFORMATION2`](#fsctl_txfs_write_backup_information2)
- [`FSCTL_UNLOCK_VOLUME`](#fsctl_unlock_volume)
- [`FSCTL_UPDATE_OVERLAY`](#fsctl_update_overlay)
- [`FSCTL_USN_TRACK_MODIFIED_RANGES`](#fsctl_usn_track_modified_ranges)
- [`FSCTL_WAIT_FOR_REPAIR`](#fsctl_wait_for_repair)
- [`FSCTL_WRITE_RAW_ENCRYPTED`](#fsctl_write_raw_encrypted)
- [`FSCTL_WRITE_USN_CLOSE_RECORD`](#fsctl_write_usn_close_record)
- [`FSCTL_WRITE_USN_REASON`](#fsctl_write_usn_reason)
- [`FixedMedia`](#fixedmedia)
- [`GUID_DEVINTERFACE_CDCHANGER`](#guid_devinterface_cdchanger)
- [`GUID_DEVINTERFACE_CDROM`](#guid_devinterface_cdrom)
- [`GUID_DEVINTERFACE_COMPORT`](#guid_devinterface_comport)
- [`GUID_DEVINTERFACE_DISK`](#guid_devinterface_disk)
- [`GUID_DEVINTERFACE_FLOPPY`](#guid_devinterface_floppy)
- [`GUID_DEVINTERFACE_HIDDEN_VOLUME`](#guid_devinterface_hidden_volume)
- [`GUID_DEVINTERFACE_MEDIUMCHANGER`](#guid_devinterface_mediumchanger)
- [`GUID_DEVINTERFACE_PARTITION`](#guid_devinterface_partition)
- [`GUID_DEVINTERFACE_SCM_PHYSICAL_DEVICE`](#guid_devinterface_scm_physical_device)
- [`GUID_DEVINTERFACE_SERENUM_BUS_ENUMERATOR`](#guid_devinterface_serenum_bus_enumerator)
- [`GUID_DEVINTERFACE_SERVICE_VOLUME`](#guid_devinterface_service_volume)
- [`GUID_DEVINTERFACE_SES`](#guid_devinterface_ses)
- [`GUID_DEVINTERFACE_STORAGEPORT`](#guid_devinterface_storageport)
- [`GUID_DEVINTERFACE_TAPE`](#guid_devinterface_tape)
- [`GUID_DEVINTERFACE_UNIFIED_ACCESS_RPMB`](#guid_devinterface_unified_access_rpmb)
- [`GUID_DEVINTERFACE_VMLUN`](#guid_devinterface_vmlun)
- [`GUID_DEVINTERFACE_VOLUME`](#guid_devinterface_volume)
- [`GUID_DEVINTERFACE_WRITEONCEDISK`](#guid_devinterface_writeoncedisk)
- [`GUID_SCM_PD_HEALTH_NOTIFICATION`](#guid_scm_pd_health_notification)
- [`GUID_SCM_PD_PASSTHROUGH_INVDIMM`](#guid_scm_pd_passthrough_invdimm)
- [`IOCTL_CHANGER_BASE`](#ioctl_changer_base)
- [`IOCTL_CHANGER_EXCHANGE_MEDIUM`](#ioctl_changer_exchange_medium)
- [`IOCTL_CHANGER_GET_ELEMENT_STATUS`](#ioctl_changer_get_element_status)
- [`IOCTL_CHANGER_GET_PARAMETERS`](#ioctl_changer_get_parameters)
- [`IOCTL_CHANGER_GET_PRODUCT_DATA`](#ioctl_changer_get_product_data)
- [`IOCTL_CHANGER_GET_STATUS`](#ioctl_changer_get_status)
- [`IOCTL_CHANGER_INITIALIZE_ELEMENT_STATUS`](#ioctl_changer_initialize_element_status)
- [`IOCTL_CHANGER_MOVE_MEDIUM`](#ioctl_changer_move_medium)
- [`IOCTL_CHANGER_QUERY_VOLUME_TAGS`](#ioctl_changer_query_volume_tags)
- [`IOCTL_CHANGER_REINITIALIZE_TRANSPORT`](#ioctl_changer_reinitialize_transport)
- [`IOCTL_CHANGER_SET_ACCESS`](#ioctl_changer_set_access)
- [`IOCTL_CHANGER_SET_POSITION`](#ioctl_changer_set_position)
- [`IOCTL_DISK_BASE`](#ioctl_disk_base)
- [`IOCTL_DISK_CHECK_VERIFY`](#ioctl_disk_check_verify)
- [`IOCTL_DISK_CONTROLLER_NUMBER`](#ioctl_disk_controller_number)
- [`IOCTL_DISK_CREATE_DISK`](#ioctl_disk_create_disk)
- [`IOCTL_DISK_DELETE_DRIVE_LAYOUT`](#ioctl_disk_delete_drive_layout)
- [`IOCTL_DISK_EJECT_MEDIA`](#ioctl_disk_eject_media)
- [`IOCTL_DISK_FIND_NEW_DEVICES`](#ioctl_disk_find_new_devices)
- [`IOCTL_DISK_FORMAT_DRIVE`](#ioctl_disk_format_drive)
- [`IOCTL_DISK_FORMAT_TRACKS`](#ioctl_disk_format_tracks)
- [`IOCTL_DISK_FORMAT_TRACKS_EX`](#ioctl_disk_format_tracks_ex)
- [`IOCTL_DISK_GET_CACHE_INFORMATION`](#ioctl_disk_get_cache_information)
- [`IOCTL_DISK_GET_DISK_ATTRIBUTES`](#ioctl_disk_get_disk_attributes)
- [`IOCTL_DISK_GET_DRIVE_GEOMETRY`](#ioctl_disk_get_drive_geometry)
- [`IOCTL_DISK_GET_DRIVE_GEOMETRY_EX`](#ioctl_disk_get_drive_geometry_ex)
- [`IOCTL_DISK_GET_DRIVE_LAYOUT`](#ioctl_disk_get_drive_layout)
- [`IOCTL_DISK_GET_DRIVE_LAYOUT_EX`](#ioctl_disk_get_drive_layout_ex)
- [`IOCTL_DISK_GET_LENGTH_INFO`](#ioctl_disk_get_length_info)
- [`IOCTL_DISK_GET_MEDIA_TYPES`](#ioctl_disk_get_media_types)
- [`IOCTL_DISK_GET_PARTITION_INFO`](#ioctl_disk_get_partition_info)
- [`IOCTL_DISK_GET_PARTITION_INFO_EX`](#ioctl_disk_get_partition_info_ex)
- [`IOCTL_DISK_GET_WRITE_CACHE_STATE`](#ioctl_disk_get_write_cache_state)
- [`IOCTL_DISK_GROW_PARTITION`](#ioctl_disk_grow_partition)
- [`IOCTL_DISK_HISTOGRAM_DATA`](#ioctl_disk_histogram_data)
- [`IOCTL_DISK_HISTOGRAM_RESET`](#ioctl_disk_histogram_reset)
- [`IOCTL_DISK_HISTOGRAM_STRUCTURE`](#ioctl_disk_histogram_structure)
- [`IOCTL_DISK_IS_WRITABLE`](#ioctl_disk_is_writable)
- [`IOCTL_DISK_LOAD_MEDIA`](#ioctl_disk_load_media)
- [`IOCTL_DISK_LOGGING`](#ioctl_disk_logging)
- [`IOCTL_DISK_MEDIA_REMOVAL`](#ioctl_disk_media_removal)
- [`IOCTL_DISK_PERFORMANCE`](#ioctl_disk_performance)
- [`IOCTL_DISK_PERFORMANCE_OFF`](#ioctl_disk_performance_off)
- [`IOCTL_DISK_REASSIGN_BLOCKS`](#ioctl_disk_reassign_blocks)
- [`IOCTL_DISK_REASSIGN_BLOCKS_EX`](#ioctl_disk_reassign_blocks_ex)
- [`IOCTL_DISK_RELEASE`](#ioctl_disk_release)
- [`IOCTL_DISK_REQUEST_DATA`](#ioctl_disk_request_data)
- [`IOCTL_DISK_REQUEST_STRUCTURE`](#ioctl_disk_request_structure)
- [`IOCTL_DISK_RESERVE`](#ioctl_disk_reserve)
- [`IOCTL_DISK_RESET_SNAPSHOT_INFO`](#ioctl_disk_reset_snapshot_info)
- [`IOCTL_DISK_SENSE_DEVICE`](#ioctl_disk_sense_device)
- [`IOCTL_DISK_SET_CACHE_INFORMATION`](#ioctl_disk_set_cache_information)
- [`IOCTL_DISK_SET_DISK_ATTRIBUTES`](#ioctl_disk_set_disk_attributes)
- [`IOCTL_DISK_SET_DRIVE_LAYOUT`](#ioctl_disk_set_drive_layout)
- [`IOCTL_DISK_SET_DRIVE_LAYOUT_EX`](#ioctl_disk_set_drive_layout_ex)
- [`IOCTL_DISK_SET_PARTITION_INFO`](#ioctl_disk_set_partition_info)
- [`IOCTL_DISK_SET_PARTITION_INFO_EX`](#ioctl_disk_set_partition_info_ex)
- [`IOCTL_DISK_UPDATE_DRIVE_SIZE`](#ioctl_disk_update_drive_size)
- [`IOCTL_DISK_UPDATE_PROPERTIES`](#ioctl_disk_update_properties)
- [`IOCTL_DISK_VERIFY`](#ioctl_disk_verify)
- [`IOCTL_SERENUM_EXPOSE_HARDWARE`](#ioctl_serenum_expose_hardware)
- [`IOCTL_SERENUM_GET_PORT_NAME`](#ioctl_serenum_get_port_name)
- [`IOCTL_SERENUM_PORT_DESC`](#ioctl_serenum_port_desc)
- [`IOCTL_SERENUM_REMOVE_HARDWARE`](#ioctl_serenum_remove_hardware)
- [`IOCTL_SERIAL_LSRMST_INSERT`](#ioctl_serial_lsrmst_insert)
- [`IOCTL_STORAGE_ALLOCATE_BC_STREAM`](#ioctl_storage_allocate_bc_stream)
- [`IOCTL_STORAGE_BASE`](#ioctl_storage_base)
- [`IOCTL_STORAGE_BREAK_RESERVATION`](#ioctl_storage_break_reservation)
- [`IOCTL_STORAGE_CHECK_PRIORITY_HINT_SUPPORT`](#ioctl_storage_check_priority_hint_support)
- [`IOCTL_STORAGE_CHECK_VERIFY`](#ioctl_storage_check_verify)
- [`IOCTL_STORAGE_CHECK_VERIFY2`](#ioctl_storage_check_verify2)
- [`IOCTL_STORAGE_DEVICE_TELEMETRY_NOTIFY`](#ioctl_storage_device_telemetry_notify)
- [`IOCTL_STORAGE_DEVICE_TELEMETRY_QUERY_CAPS`](#ioctl_storage_device_telemetry_query_caps)
- [`IOCTL_STORAGE_EJECTION_CONTROL`](#ioctl_storage_ejection_control)
- [`IOCTL_STORAGE_EJECT_MEDIA`](#ioctl_storage_eject_media)
- [`IOCTL_STORAGE_ENABLE_IDLE_POWER`](#ioctl_storage_enable_idle_power)
- [`IOCTL_STORAGE_EVENT_NOTIFICATION`](#ioctl_storage_event_notification)
- [`IOCTL_STORAGE_FAILURE_PREDICTION_CONFIG`](#ioctl_storage_failure_prediction_config)
- [`IOCTL_STORAGE_FIND_NEW_DEVICES`](#ioctl_storage_find_new_devices)
- [`IOCTL_STORAGE_FREE_BC_STREAM`](#ioctl_storage_free_bc_stream)
- [`IOCTL_STORAGE_GET_BC_PROPERTIES`](#ioctl_storage_get_bc_properties)
- [`IOCTL_STORAGE_GET_DEVICE_NUMBER`](#ioctl_storage_get_device_number)
- [`IOCTL_STORAGE_GET_DEVICE_TELEMETRY`](#ioctl_storage_get_device_telemetry)
- [`IOCTL_STORAGE_GET_DEVICE_TELEMETRY_RAW`](#ioctl_storage_get_device_telemetry_raw)
- [`IOCTL_STORAGE_GET_HOTPLUG_INFO`](#ioctl_storage_get_hotplug_info)
- [`IOCTL_STORAGE_GET_IDLE_POWERUP_REASON`](#ioctl_storage_get_idle_powerup_reason)
- [`IOCTL_STORAGE_GET_LB_PROVISIONING_MAP_RESOURCES`](#ioctl_storage_get_lb_provisioning_map_resources)
- [`IOCTL_STORAGE_GET_MEDIA_SERIAL_NUMBER`](#ioctl_storage_get_media_serial_number)
- [`IOCTL_STORAGE_GET_MEDIA_TYPES`](#ioctl_storage_get_media_types)
- [`IOCTL_STORAGE_GET_MEDIA_TYPES_EX`](#ioctl_storage_get_media_types_ex)
- [`IOCTL_STORAGE_LOAD_MEDIA`](#ioctl_storage_load_media)
- [`IOCTL_STORAGE_LOAD_MEDIA2`](#ioctl_storage_load_media2)
- [`IOCTL_STORAGE_MANAGE_DATA_SET_ATTRIBUTES`](#ioctl_storage_manage_data_set_attributes)
- [`IOCTL_STORAGE_MCN_CONTROL`](#ioctl_storage_mcn_control)
- [`IOCTL_STORAGE_MEDIA_REMOVAL`](#ioctl_storage_media_removal)
- [`IOCTL_STORAGE_PERSISTENT_RESERVE_IN`](#ioctl_storage_persistent_reserve_in)
- [`IOCTL_STORAGE_PERSISTENT_RESERVE_OUT`](#ioctl_storage_persistent_reserve_out)
- [`IOCTL_STORAGE_POWER_ACTIVE`](#ioctl_storage_power_active)
- [`IOCTL_STORAGE_POWER_IDLE`](#ioctl_storage_power_idle)
- [`IOCTL_STORAGE_PREDICT_FAILURE`](#ioctl_storage_predict_failure)
- [`IOCTL_STORAGE_QUERY_PROPERTY`](#ioctl_storage_query_property)
- [`IOCTL_STORAGE_READ_CAPACITY`](#ioctl_storage_read_capacity)
- [`IOCTL_STORAGE_RELEASE`](#ioctl_storage_release)
- [`IOCTL_STORAGE_RESERVE`](#ioctl_storage_reserve)
- [`IOCTL_STORAGE_RESET_BUS`](#ioctl_storage_reset_bus)
- [`IOCTL_STORAGE_RESET_DEVICE`](#ioctl_storage_reset_device)
- [`IOCTL_STORAGE_SET_HOTPLUG_INFO`](#ioctl_storage_set_hotplug_info)
- [`IOCTL_STORAGE_START_DATA_INTEGRITY_CHECK`](#ioctl_storage_start_data_integrity_check)
- [`IOCTL_STORAGE_STOP_DATA_INTEGRITY_CHECK`](#ioctl_storage_stop_data_integrity_check)
- [`IOCTL_VOLUME_BASE`](#ioctl_volume_base)
- [`IOCTL_VOLUME_GET_GPT_ATTRIBUTES`](#ioctl_volume_get_gpt_attributes)
- [`IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`](#ioctl_volume_get_volume_disk_extents)
- [`IOCTL_VOLUME_IS_CLUSTERED`](#ioctl_volume_is_clustered)
- [`IOCTL_VOLUME_OFFLINE`](#ioctl_volume_offline)
- [`IOCTL_VOLUME_ONLINE`](#ioctl_volume_online)
- [`METHOD_BUFFERED`](#method_buffered)
- [`METHOD_IN_DIRECT`](#method_in_direct)
- [`METHOD_NEITHER`](#method_neither)
- [`METHOD_OUT_DIRECT`](#method_out_direct)
- [`OBSOLETE_DISK_GET_WRITE_CACHE_STATE`](#obsolete_disk_get_write_cache_state)
- [`OBSOLETE_IOCTL_STORAGE_RESET_BUS`](#obsolete_ioctl_storage_reset_bus)
- [`OBSOLETE_IOCTL_STORAGE_RESET_DEVICE`](#obsolete_ioctl_storage_reset_device)
- [`PARTITION_STYLE_GPT`](#partition_style_gpt)
- [`PARTITION_STYLE_MBR`](#partition_style_mbr)
- [`PARTITION_STYLE_RAW`](#partition_style_raw)
- [`PropertyExistsQuery`](#propertyexistsquery)
- [`PropertyMaskQuery`](#propertymaskquery)
- [`PropertyQueryMaxDefined`](#propertyquerymaxdefined)
- [`PropertyStandardQuery`](#propertystandardquery)
- [`RemovableMedia`](#removablemedia)
- [`SMART_GET_VERSION`](#smart_get_version)
- [`SMART_RCV_DRIVE_DATA`](#smart_rcv_drive_data)
- [`SMART_SEND_DRIVE_COMMAND`](#smart_send_drive_command)
- [`StorageAccessAlignmentProperty`](#storageaccessalignmentproperty)
- [`StorageAdapterCryptoProperty`](#storageadaptercryptoproperty)
- [`StorageAdapterPhysicalTopologyProperty`](#storageadapterphysicaltopologyproperty)
- [`StorageAdapterProperty`](#storageadapterproperty)
- [`StorageAdapterProtocolSpecificProperty`](#storageadapterprotocolspecificproperty)
- [`StorageAdapterSerialNumberProperty`](#storageadapterserialnumberproperty)
- [`StorageAdapterTemperatureProperty`](#storageadaptertemperatureproperty)
- [`StorageDeviceAttributesProperty`](#storagedeviceattributesproperty)
- [`StorageDeviceCopyOffloadProperty`](#storagedevicecopyoffloadproperty)
- [`StorageDeviceDeviceTelemetryProperty`](#storagedevicedevicetelemetryproperty)
- [`StorageDeviceIdProperty`](#storagedeviceidproperty)
- [`StorageDeviceIoCapabilityProperty`](#storagedeviceiocapabilityproperty)
- [`StorageDeviceLBProvisioningProperty`](#storagedevicelbprovisioningproperty)
- [`StorageDeviceLocationProperty`](#storagedevicelocationproperty)
- [`StorageDeviceManagementStatus`](#storagedevicemanagementstatus)
- [`StorageDeviceMediumProductType`](#storagedevicemediumproducttype)
- [`StorageDeviceNumaProperty`](#storagedevicenumaproperty)
- [`StorageDevicePhysicalTopologyProperty`](#storagedevicephysicaltopologyproperty)
- [`StorageDevicePowerProperty`](#storagedevicepowerproperty)
- [`StorageDeviceProperty`](#storagedeviceproperty)
- [`StorageDeviceProtocolSpecificProperty`](#storagedeviceprotocolspecificproperty)
- [`StorageDeviceResiliencyProperty`](#storagedeviceresiliencyproperty)
- [`StorageDeviceSeekPenaltyProperty`](#storagedeviceseekpenaltyproperty)
- [`StorageDeviceTemperatureProperty`](#storagedevicetemperatureproperty)
- [`StorageDeviceTrimProperty`](#storagedevicetrimproperty)
- [`StorageDeviceUniqueIdProperty`](#storagedeviceuniqueidproperty)
- [`StorageDeviceUnsafeShutdownCount`](#storagedeviceunsafeshutdowncount)
- [`StorageDeviceWriteAggregationProperty`](#storagedevicewriteaggregationproperty)
- [`StorageDeviceWriteCacheProperty`](#storagedevicewritecacheproperty)
- [`StorageDeviceZonedDeviceProperty`](#storagedevicezoneddeviceproperty)
- [`StorageMiniportProperty`](#storageminiportproperty)
- [`Unknown`](#unknown)
- [`WDI_STORAGE_PREDICT_FAILURE_DPS_GUID`](#wdi_storage_predict_failure_dps_guid)
- [`WMI_DISK_GEOMETRY_GUID`](#wmi_disk_geometry_guid)

**Type Aliases**

- [`DEVICE_TYPE`](#device_type)
- [`MEDIA_TYPE`](#media_type)
- [`PARTITION_STYLE`](#partition_style)
- [`PCREATE_DISK`](#pcreate_disk)
- [`PCREATE_DISK_GPT`](#pcreate_disk_gpt)
- [`PCREATE_DISK_MBR`](#pcreate_disk_mbr)
- [`PDEVICE_TRIM_DESCRIPTOR`](#pdevice_trim_descriptor)
- [`PDISK_EXTENT`](#pdisk_extent)
- [`PDISK_GEOMETRY`](#pdisk_geometry)
- [`PDISK_PERFORMANCE`](#pdisk_performance)
- [`PDRIVE_LAYOUT_INFORMATION`](#pdrive_layout_information)
- [`PDRIVE_LAYOUT_INFORMATION_EX`](#pdrive_layout_information_ex)
- [`PDRIVE_LAYOUT_INFORMATION_GPT`](#pdrive_layout_information_gpt)
- [`PDRIVE_LAYOUT_INFORMATION_MBR`](#pdrive_layout_information_mbr)
- [`PFSCTL_QUERY_FAT_BPB_BUFFER`](#pfsctl_query_fat_bpb_buffer)
- [`PGET_LENGTH_INFORMATION`](#pget_length_information)
- [`PMEDIA_TYPE`](#pmedia_type)
- [`PMOVE_FILE_DATA`](#pmove_file_data)
- [`PMOVE_FILE_RECORD_DATA`](#pmove_file_record_data)
- [`PNTFS_EXTENDED_VOLUME_DATA`](#pntfs_extended_volume_data)
- [`PNTFS_FILE_RECORD_INPUT_BUFFER`](#pntfs_file_record_input_buffer)
- [`PNTFS_FILE_RECORD_OUTPUT_BUFFER`](#pntfs_file_record_output_buffer)
- [`PNTFS_VOLUME_DATA_BUFFER`](#pntfs_volume_data_buffer)
- [`PPARTITION_INFORMATION`](#ppartition_information)
- [`PPARTITION_INFORMATION_EX`](#ppartition_information_ex)
- [`PPARTITION_INFORMATION_GPT`](#ppartition_information_gpt)
- [`PPARTITION_INFORMATION_MBR`](#ppartition_information_mbr)
- [`PPATHNAME_BUFFER`](#ppathname_buffer)
- [`PREASSIGN_BLOCKS`](#preassign_blocks)
- [`PREASSIGN_BLOCKS_EX`](#preassign_blocks_ex)
- [`PREFS_VOLUME_DATA_BUFFER`](#prefs_volume_data_buffer)
- [`PRETRIEVAL_POINTERS_BUFFER`](#pretrieval_pointers_buffer)
- [`PSET_PARTITION_INFORMATION`](#pset_partition_information)
- [`PSTARTING_LCN_INPUT_BUFFER`](#pstarting_lcn_input_buffer)
- [`PSTARTING_VCN_INPUT_BUFFER`](#pstarting_vcn_input_buffer)
- [`PSTORAGE_DEVICE_NUMBER`](#pstorage_device_number)
- [`PSTORAGE_DEVICE_NUMBERS`](#pstorage_device_numbers)
- [`PSTORAGE_PROPERTY_ID`](#pstorage_property_id)
- [`PSTORAGE_PROPERTY_QUERY`](#pstorage_property_query)
- [`PSTORAGE_QUERY_TYPE`](#pstorage_query_type)
- [`PVERIFY_INFORMATION`](#pverify_information)
- [`PVOLUME_BITMAP_BUFFER`](#pvolume_bitmap_buffer)
- [`PVOLUME_DISK_EXTENTS`](#pvolume_disk_extents)
- [`SET_PARTITION_INFORMATION_GPT`](#set_partition_information_gpt)
- [`SET_PARTITION_INFORMATION_MBR`](#set_partition_information_mbr)
- [`STORAGE_PROPERTY_ID`](#storage_property_id)
- [`STORAGE_QUERY_TYPE`](#storage_query_type)

---

## winapi::um::winioctl::CREATE_DISK

*Struct*

**Fields:**
- `PartitionStyle: PARTITION_STYLE`
- `u: CREATE_DISK_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREATE_DISK`



## winapi::um::winioctl::CREATE_DISK_GPT

*Struct*

**Fields:**
- `DiskId: shared::guiddef::GUID`
- `MaxPartitionCount: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREATE_DISK_GPT`



## winapi::um::winioctl::CREATE_DISK_MBR

*Struct*

**Fields:**
- `Signature: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREATE_DISK_MBR`



## winapi::um::winioctl::CREATE_DISK_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Mbr(self: &Self) -> &CREATE_DISK_MBR`
- `fn Mbr_mut(self: & mut Self) -> & mut CREATE_DISK_MBR`
- `fn Gpt(self: &Self) -> &CREATE_DISK_GPT`
- `fn Gpt_mut(self: & mut Self) -> & mut CREATE_DISK_GPT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREATE_DISK_u`



## winapi::um::winioctl::CTL_CODE

*Function*

```rust
fn CTL_CODE(DeviceType: shared::minwindef::DWORD, Function: shared::minwindef::DWORD, Method: shared::minwindef::DWORD, Access: shared::minwindef::DWORD) -> shared::minwindef::DWORD
```



## winapi::um::winioctl::DEVICE_TRIM_DESCRIPTOR

*Struct*

**Fields:**
- `Version: shared::minwindef::DWORD`
- `Size: shared::minwindef::DWORD`
- `TrimEnabled: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DEVICE_TRIM_DESCRIPTOR`



## winapi::um::winioctl::DEVICE_TYPE

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winioctl::DEVPKEY_Storage_Portable

*Constant*: `DEVPROPKEY`



## winapi::um::winioctl::DEVPKEY_Storage_Removable_Media

*Constant*: `DEVPROPKEY`



## winapi::um::winioctl::DEVPKEY_Storage_System_Critical

*Constant*: `DEVPROPKEY`



## winapi::um::winioctl::DISK_EXTENT

*Struct*

**Fields:**
- `DiskNumber: shared::minwindef::DWORD`
- `StartingOffset: um::winnt::LARGE_INTEGER`
- `ExtentLength: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DISK_EXTENT`



## winapi::um::winioctl::DISK_GEOMETRY

*Struct*

**Fields:**
- `Cylinders: um::winnt::LARGE_INTEGER`
- `MediaType: MEDIA_TYPE`
- `TracksPerCylinder: shared::minwindef::DWORD`
- `SectorsPerTrack: shared::minwindef::DWORD`
- `BytesPerSector: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DISK_GEOMETRY`



## winapi::um::winioctl::DISK_GEOMETRY_EX

*Struct*

**Fields:**
- `Geometry: DISK_GEOMETRY`
- `DiskSize: um::winnt::LARGE_INTEGER`
- `Data: [shared::minwindef::BYTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DISK_GEOMETRY_EX`



## winapi::um::winioctl::DISK_PERFORMANCE

*Struct*

**Fields:**
- `BytesRead: um::winnt::LARGE_INTEGER`
- `BytesWritten: um::winnt::LARGE_INTEGER`
- `ReadTime: um::winnt::LARGE_INTEGER`
- `WriteTime: um::winnt::LARGE_INTEGER`
- `IdleTime: um::winnt::LARGE_INTEGER`
- `ReadCount: shared::minwindef::DWORD`
- `WriteCount: shared::minwindef::DWORD`
- `QueueDepth: shared::minwindef::DWORD`
- `SplitCount: shared::minwindef::DWORD`
- `QueryTime: um::winnt::LARGE_INTEGER`
- `StorageDeviceNumber: shared::minwindef::DWORD`
- `StorageManagerName: [um::winnt::WCHAR; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DISK_PERFORMANCE`



## winapi::um::winioctl::DRIVE_LAYOUT_INFORMATION

*Struct*

**Fields:**
- `PartitionCount: shared::minwindef::DWORD`
- `Signature: shared::minwindef::DWORD`
- `PartitionEntry: [PARTITION_INFORMATION; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DRIVE_LAYOUT_INFORMATION`



## winapi::um::winioctl::DRIVE_LAYOUT_INFORMATION_EX

*Struct*

**Fields:**
- `PartitionStyle: shared::minwindef::DWORD`
- `PartitionCount: shared::minwindef::DWORD`
- `u: DRIVE_LAYOUT_INFORMATION_EX_u`
- `PartitionEntry: [PARTITION_INFORMATION_EX; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DRIVE_LAYOUT_INFORMATION_EX`



## winapi::um::winioctl::DRIVE_LAYOUT_INFORMATION_EX_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Mbr(self: &Self) -> &DRIVE_LAYOUT_INFORMATION_MBR`
- `fn Mbr_mut(self: & mut Self) -> & mut DRIVE_LAYOUT_INFORMATION_MBR`
- `fn Gpt(self: &Self) -> &DRIVE_LAYOUT_INFORMATION_GPT`
- `fn Gpt_mut(self: & mut Self) -> & mut DRIVE_LAYOUT_INFORMATION_GPT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DRIVE_LAYOUT_INFORMATION_EX_u`



## winapi::um::winioctl::DRIVE_LAYOUT_INFORMATION_GPT

*Struct*

**Fields:**
- `DiskId: shared::guiddef::GUID`
- `StartingUsableOffset: um::winnt::LARGE_INTEGER`
- `UsableLength: um::winnt::LARGE_INTEGER`
- `MaxPartitionCount: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DRIVE_LAYOUT_INFORMATION_GPT`



## winapi::um::winioctl::DRIVE_LAYOUT_INFORMATION_MBR

*Struct*

**Fields:**
- `Signature: shared::minwindef::DWORD`
- `CheckSum: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DRIVE_LAYOUT_INFORMATION_MBR`



## winapi::um::winioctl::F3_120M_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_128Mb_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_1Pt23_1024

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_1Pt2_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_1Pt44_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_200Mb_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_20Pt8_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_230Mb_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_240M_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_2Pt88_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_32M_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_640_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F3_720_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_160_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_180_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_1Pt23_1024

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_1Pt2_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_320_1024

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_320_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_360_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_640_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F5_720_512

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::F8_256_128

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::FILE_ANY_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FILE_DEVICE_8042_PORT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_ACPI

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_BATTERY

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_BEEP

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_BIOMETRIC

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_BLUETOOTH

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_BUS_EXTENDER

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_CD_ROM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_CD_ROM_FILE_SYSTEM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_CHANGER

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_CONSOLE

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_CONTROLLER

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_CRYPT_PROVIDER

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_DATALINK

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_DEVAPI

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_DFS

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_DFS_FILE_SYSTEM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_DFS_VOLUME

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_DISK

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_DISK_FILE_SYSTEM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_DVD

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_EHSTOR

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_FILE_SYSTEM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_FIPS

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_FULLSCREEN_VIDEO

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_GPIO

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_INFINIBAND

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_INPORT_PORT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_KEYBOARD

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_KS

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_KSEC

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MAILSLOT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MASS_STORAGE

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MIDI_IN

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MIDI_OUT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MODEM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MOUSE

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MT_COMPOSITE

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MT_TRANSPORT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_MULTI_UNC_PROVIDER

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_NAMED_PIPE

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_NETWORK

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_NETWORK_BROWSER

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_NETWORK_FILE_SYSTEM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_NETWORK_REDIRECTOR

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_NFP

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_NULL

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_PARALLEL_PORT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_PHYSICAL_NETCARD

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_PMI

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_POINT_OF_SERVICE

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_PRINTER

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SCANNER

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SCREEN

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SERENUM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SERIAL_MOUSE_PORT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SERIAL_PORT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SMARTCARD

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SMB

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SOUND

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_STORAGE_REPLICATION

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_STREAMS

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_SYSENV

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_TAPE

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_TAPE_FILE_SYSTEM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_TERMSRV

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_TRANSPORT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_TRUST_ENV

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_UCM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_UCMTCPCI

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_UNKNOWN

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_USBEX

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_VDM

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_VIDEO

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_VIRTUAL_BLOCK

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_VIRTUAL_DISK

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_VMBUS

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_WAVE_IN

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_WAVE_OUT

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_DEVICE_WPD

*Constant*: `DEVICE_TYPE`



## winapi::um::winioctl::FILE_READ_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FILE_SPECIAL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FILE_WRITE_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_ADD_OVERLAY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_ADVANCE_FILE_ID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_ALLOW_EXTENDED_DASD_IO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CORRUPTION_HANDLING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CREATE_OR_GET_OBJECT_ID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CREATE_USN_JOURNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSC_INTERNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_GET_VOLUME_NAME_FOR_VOLUME_MOUNT_POINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_GET_VOLUME_PATH_NAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_GET_VOLUME_PATH_NAMES_FOR_VOLUME_NAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_H_BREAKING_SYNC_TUNNEL_REQUEST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_INTERNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_MGMT_LOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_QUERY_DOWN_LEVEL_FILE_SYSTEM_CHARACTERISTICS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_QUERY_VETO_FILE_DIRECT_IO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_SYNC_TUNNEL_REQUEST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_CSV_TUNNEL_REQUEST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DEDUP_FILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DEDUP_QUERY_FILE_HASHES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DEDUP_QUERY_RANGE_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DEDUP_QUERY_REPARSE_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DELETE_EXTERNAL_BACKING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DELETE_OBJECT_ID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DELETE_REPARSE_POINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DELETE_USN_JOURNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DFSR_SET_GHOST_HANDLE_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DISABLE_LOCAL_BUFFERING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_DISMOUNT_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_ENABLE_UPGRADE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_ENCRYPTION_FSCTL_IO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_ENUM_EXTERNAL_BACKING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_ENUM_OVERLAY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_ENUM_USN_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_EXTEND_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_FILESYSTEM_GET_STATISTICS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_FILE_LEVEL_TRIM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_FILE_PREFETCH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_FILE_TYPE_NOTIFICATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_FIND_FILES_BY_SID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_BOOT_AREA_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_COMPRESSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_EXTERNAL_BACKING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_INTEGRITY_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_NTFS_FILE_RECORD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_NTFS_VOLUME_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_OBJECT_ID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_REFS_VOLUME_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_REPAIR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_REPARSE_POINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_RETRIEVAL_POINTERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_RETRIEVAL_POINTER_BASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_GET_VOLUME_BITMAP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_INITIATE_REPAIR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_INVALIDATE_VOLUMES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_IS_CSV_FILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_IS_FILE_ON_CSV_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_IS_PATHNAME_VALID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_IS_VOLUME_DIRTY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_IS_VOLUME_MOUNTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_IS_VOLUME_OWNED_BYCSVFS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_LOCK_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_LOOKUP_STREAM_FROM_CLUSTER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_MAKE_MEDIA_COMPATIBLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_MARK_AS_SYSTEM_HIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_MARK_HANDLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_MARK_VOLUME_DIRTY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_MOVE_FILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_OFFLOAD_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_OFFLOAD_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_OPBATCH_ACK_CLOSE_PENDING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_OPLOCK_BREAK_ACKNOWLEDGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_OPLOCK_BREAK_ACK_NO_2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_OPLOCK_BREAK_NOTIFY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_ALLOCATED_RANGES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_DEPENDENT_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_FAT_BPB

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_FAT_BPB_BUFFER

*Struct*

**Fields:**
- `First0x24BytesOfBootSector: [shared::minwindef::BYTE; 36]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FSCTL_QUERY_FAT_BPB_BUFFER`



## winapi::um::winioctl::FSCTL_QUERY_FILE_LAYOUT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_FILE_REGIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_FILE_SYSTEM_RECOGNITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_ON_DISK_VOLUME_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_PAGEFILE_ENCRYPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_PERSISTENT_VOLUME_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_REGION_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_RETRIEVAL_POINTERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_SHARED_VIRTUAL_DISK_SUPPORT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_SPARING_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_STORAGE_CLASSES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_QUERY_USN_JOURNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_READ_FILE_USN_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_READ_FROM_PLEX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_READ_RAW_ENCRYPTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_READ_USN_JOURNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_RECALL_FILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_REMOVE_OVERLAY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_REPAIR_COPIES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_REQUEST_BATCH_OPLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_REQUEST_FILTER_OPLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_REQUEST_OPLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_REQUEST_OPLOCK_LEVEL_1

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_REQUEST_OPLOCK_LEVEL_2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_RESET_VOLUME_ALLOCATION_HINTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_RKF_INTERNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SCRUB_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SD_GLOBAL_CHANGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SECURITY_ID_CHECK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_BOOTLOADER_ACCESSED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_COMPRESSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_DEFECT_MANAGEMENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_ENCRYPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_EXTERNAL_BACKING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_INTEGRITY_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_OBJECT_ID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_OBJECT_ID_EXTENDED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_PERSISTENT_VOLUME_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_PURGE_FAILURE_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_REPAIR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_REPARSE_POINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_SHORT_NAME_BEHAVIOR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_SPARSE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_VOLUME_COMPRESSION_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_ZERO_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SET_ZERO_ON_DEALLOCATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SHRINK_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SIS_COPYFILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SIS_LINK_FILES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SVHDX_SET_INITIATOR_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_SVHDX_SYNC_TUNNEL_REQUEST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_CREATE_MINIVERSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_CREATE_SECONDARY_RM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_GET_METADATA_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_GET_TRANSACTED_VERSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_LIST_TRANSACTIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_LIST_TRANSACTION_LOCKED_FILES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_MODIFY_RM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_QUERY_RM_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_READ_BACKUP_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_READ_BACKUP_INFORMATION2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_ROLLFORWARD_REDO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_ROLLFORWARD_UNDO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_SAVEPOINT_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_SHUTDOWN_RM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_START_RM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_TRANSACTION_ACTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_WRITE_BACKUP_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_TXFS_WRITE_BACKUP_INFORMATION2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_UNLOCK_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_UPDATE_OVERLAY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_USN_TRACK_MODIFIED_RANGES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_WAIT_FOR_REPAIR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_WRITE_RAW_ENCRYPTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_WRITE_USN_CLOSE_RECORD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FSCTL_WRITE_USN_REASON

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::FixedMedia

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::GET_LENGTH_INFORMATION

*Struct*

**Fields:**
- `Length: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GET_LENGTH_INFORMATION`



## winapi::um::winioctl::GUID_DEVINTERFACE_CDCHANGER

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_CDROM

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_COMPORT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_DISK

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_FLOPPY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_HIDDEN_VOLUME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_MEDIUMCHANGER

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_PARTITION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_SCM_PHYSICAL_DEVICE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_SERENUM_BUS_ENUMERATOR

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_SERVICE_VOLUME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_SES

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_STORAGEPORT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_TAPE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_UNIFIED_ACCESS_RPMB

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_VMLUN

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_VOLUME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_DEVINTERFACE_WRITEONCEDISK

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_SCM_PD_HEALTH_NOTIFICATION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::GUID_SCM_PD_PASSTHROUGH_INVDIMM

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::IOCTL_CHANGER_BASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_EXCHANGE_MEDIUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_GET_ELEMENT_STATUS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_GET_PARAMETERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_GET_PRODUCT_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_GET_STATUS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_INITIALIZE_ELEMENT_STATUS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_MOVE_MEDIUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_QUERY_VOLUME_TAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_REINITIALIZE_TRANSPORT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_SET_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_CHANGER_SET_POSITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_BASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_CHECK_VERIFY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_CONTROLLER_NUMBER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_CREATE_DISK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_DELETE_DRIVE_LAYOUT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_EJECT_MEDIA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_FIND_NEW_DEVICES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_FORMAT_DRIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_FORMAT_TRACKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_FORMAT_TRACKS_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_CACHE_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_DISK_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_DRIVE_GEOMETRY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_DRIVE_GEOMETRY_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_DRIVE_LAYOUT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_DRIVE_LAYOUT_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_LENGTH_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_MEDIA_TYPES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_PARTITION_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_PARTITION_INFO_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GET_WRITE_CACHE_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_GROW_PARTITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_HISTOGRAM_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_HISTOGRAM_RESET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_HISTOGRAM_STRUCTURE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_IS_WRITABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_LOAD_MEDIA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_LOGGING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_MEDIA_REMOVAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_PERFORMANCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_PERFORMANCE_OFF

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_REASSIGN_BLOCKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_REASSIGN_BLOCKS_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_RELEASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_REQUEST_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_REQUEST_STRUCTURE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_RESERVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_RESET_SNAPSHOT_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_SENSE_DEVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_SET_CACHE_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_SET_DISK_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_SET_DRIVE_LAYOUT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_SET_DRIVE_LAYOUT_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_SET_PARTITION_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_SET_PARTITION_INFO_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_UPDATE_DRIVE_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_UPDATE_PROPERTIES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_DISK_VERIFY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_SERENUM_EXPOSE_HARDWARE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_SERENUM_GET_PORT_NAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_SERENUM_PORT_DESC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_SERENUM_REMOVE_HARDWARE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_SERIAL_LSRMST_INSERT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_ALLOCATE_BC_STREAM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_BASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_BREAK_RESERVATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_CHECK_PRIORITY_HINT_SUPPORT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_CHECK_VERIFY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_CHECK_VERIFY2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_DEVICE_TELEMETRY_NOTIFY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_DEVICE_TELEMETRY_QUERY_CAPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_EJECTION_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_EJECT_MEDIA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_ENABLE_IDLE_POWER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_EVENT_NOTIFICATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_FAILURE_PREDICTION_CONFIG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_FIND_NEW_DEVICES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_FREE_BC_STREAM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_BC_PROPERTIES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_DEVICE_NUMBER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_DEVICE_TELEMETRY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_DEVICE_TELEMETRY_RAW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_HOTPLUG_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_IDLE_POWERUP_REASON

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_LB_PROVISIONING_MAP_RESOURCES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_MEDIA_SERIAL_NUMBER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_MEDIA_TYPES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_GET_MEDIA_TYPES_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_LOAD_MEDIA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_LOAD_MEDIA2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_MANAGE_DATA_SET_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_MCN_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_MEDIA_REMOVAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_PERSISTENT_RESERVE_IN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_PERSISTENT_RESERVE_OUT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_POWER_ACTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_POWER_IDLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_PREDICT_FAILURE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_QUERY_PROPERTY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_READ_CAPACITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_RELEASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_RESERVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_RESET_BUS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_RESET_DEVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_SET_HOTPLUG_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_START_DATA_INTEGRITY_CHECK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_STORAGE_STOP_DATA_INTEGRITY_CHECK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_VOLUME_BASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_VOLUME_GET_GPT_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_VOLUME_IS_CLUSTERED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_VOLUME_OFFLINE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::IOCTL_VOLUME_ONLINE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::MEDIA_TYPE

*Type Alias*: `u32`



## winapi::um::winioctl::METHOD_BUFFERED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::METHOD_IN_DIRECT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::METHOD_NEITHER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::METHOD_OUT_DIRECT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::MOVE_FILE_DATA

*Struct*

**Fields:**
- `FileHandle: um::winnt::HANDLE`
- `StartingVcn: um::winnt::LARGE_INTEGER`
- `StartingLcn: um::winnt::LARGE_INTEGER`
- `ClusterCount: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MOVE_FILE_DATA`



## winapi::um::winioctl::MOVE_FILE_RECORD_DATA

*Struct*

**Fields:**
- `FileHandle: um::winnt::HANDLE`
- `SourceFileRecord: um::winnt::LARGE_INTEGER`
- `TargetFileRecord: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MOVE_FILE_RECORD_DATA`



## winapi::um::winioctl::NTFS_EXTENDED_VOLUME_DATA

*Struct*

**Fields:**
- `ByteCount: shared::minwindef::DWORD`
- `MajorVersion: shared::minwindef::WORD`
- `MinorVersion: shared::minwindef::WORD`
- `BytesPerPhysicalSector: shared::minwindef::DWORD`
- `LfsMajorVersion: shared::minwindef::WORD`
- `LfsMinorVersion: shared::minwindef::WORD`
- `MaxDeviceTrimExtentCount: shared::minwindef::DWORD`
- `MaxDeviceTrimByteCount: shared::minwindef::DWORD`
- `MaxVolumeTrimExtentCount: shared::minwindef::DWORD`
- `MaxVolumeTrimByteCount: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NTFS_EXTENDED_VOLUME_DATA`



## winapi::um::winioctl::NTFS_FILE_RECORD_INPUT_BUFFER

*Struct*

**Fields:**
- `FileReferenceNumber: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NTFS_FILE_RECORD_INPUT_BUFFER`



## winapi::um::winioctl::NTFS_FILE_RECORD_OUTPUT_BUFFER

*Struct*

**Fields:**
- `FileReferenceNumber: um::winnt::LARGE_INTEGER`
- `FileRecordLength: shared::minwindef::DWORD`
- `FileRecordBuffer: [shared::minwindef::BYTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NTFS_FILE_RECORD_OUTPUT_BUFFER`



## winapi::um::winioctl::NTFS_VOLUME_DATA_BUFFER

*Struct*

**Fields:**
- `VolumeSerialNumber: um::winnt::LARGE_INTEGER`
- `NumberSectors: um::winnt::LARGE_INTEGER`
- `TotalClusters: um::winnt::LARGE_INTEGER`
- `FreeClusters: um::winnt::LARGE_INTEGER`
- `TotalReserved: um::winnt::LARGE_INTEGER`
- `BytesPerSector: shared::minwindef::DWORD`
- `BytesPerCluster: shared::minwindef::DWORD`
- `BytesPerFileRecordSegment: shared::minwindef::DWORD`
- `ClustersPerFileRecordSegment: shared::minwindef::DWORD`
- `MftValidDataLength: um::winnt::LARGE_INTEGER`
- `MftStartLcn: um::winnt::LARGE_INTEGER`
- `Mft2StartLcn: um::winnt::LARGE_INTEGER`
- `MftZoneStart: um::winnt::LARGE_INTEGER`
- `MftZoneEnd: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NTFS_VOLUME_DATA_BUFFER`



## winapi::um::winioctl::OBSOLETE_DISK_GET_WRITE_CACHE_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::OBSOLETE_IOCTL_STORAGE_RESET_BUS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::OBSOLETE_IOCTL_STORAGE_RESET_DEVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::PARTITION_INFORMATION

*Struct*

**Fields:**
- `StartingOffset: um::winnt::LARGE_INTEGER`
- `PartitionLength: um::winnt::LARGE_INTEGER`
- `HiddenSectors: shared::minwindef::DWORD`
- `PartitionNumber: shared::minwindef::DWORD`
- `PartitionType: shared::minwindef::BYTE`
- `BootIndicator: um::winnt::BOOLEAN`
- `RecognizedPartition: um::winnt::BOOLEAN`
- `RewritePartition: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PARTITION_INFORMATION`



## winapi::um::winioctl::PARTITION_INFORMATION_EX

*Struct*

**Fields:**
- `PartitionStyle: PARTITION_STYLE`
- `StartingOffset: um::winnt::LARGE_INTEGER`
- `PartitionLength: um::winnt::LARGE_INTEGER`
- `PartitionNumber: shared::minwindef::DWORD`
- `RewritePartition: um::winnt::BOOLEAN`
- `u: PARTITION_INFORMATION_EX_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PARTITION_INFORMATION_EX`



## winapi::um::winioctl::PARTITION_INFORMATION_EX_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Mbr(self: &Self) -> &PARTITION_INFORMATION_MBR`
- `fn Mbr_mut(self: & mut Self) -> & mut PARTITION_INFORMATION_MBR`
- `fn Gpt(self: &Self) -> &PARTITION_INFORMATION_GPT`
- `fn Gpt_mut(self: & mut Self) -> & mut PARTITION_INFORMATION_GPT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PARTITION_INFORMATION_EX_u`



## winapi::um::winioctl::PARTITION_INFORMATION_GPT

*Struct*

**Fields:**
- `PartitionType: shared::guiddef::GUID`
- `PartitionId: shared::guiddef::GUID`
- `Attributes: shared::basetsd::DWORD64`
- `Name: [um::winnt::WCHAR; 36]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PARTITION_INFORMATION_GPT`



## winapi::um::winioctl::PARTITION_INFORMATION_MBR

*Struct*

**Fields:**
- `PartitionType: shared::minwindef::BYTE`
- `BootIndicator: um::winnt::BOOLEAN`
- `RecognizedPartition: um::winnt::BOOLEAN`
- `HiddenSectors: shared::minwindef::DWORD`
- `PartitionId: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PARTITION_INFORMATION_MBR`



## winapi::um::winioctl::PARTITION_STYLE

*Type Alias*: `u32`



## winapi::um::winioctl::PARTITION_STYLE_GPT

*Constant*: `PARTITION_STYLE`



## winapi::um::winioctl::PARTITION_STYLE_MBR

*Constant*: `PARTITION_STYLE`



## winapi::um::winioctl::PARTITION_STYLE_RAW

*Constant*: `PARTITION_STYLE`



## winapi::um::winioctl::PATHNAME_BUFFER

*Struct*

**Fields:**
- `PathNameLength: shared::minwindef::DWORD`
- `Name: [um::winnt::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PATHNAME_BUFFER`



## winapi::um::winioctl::PCREATE_DISK

*Type Alias*: `*mut CREATE_DISK`



## winapi::um::winioctl::PCREATE_DISK_GPT

*Type Alias*: `*mut CREATE_DISK_GPT`



## winapi::um::winioctl::PCREATE_DISK_MBR

*Type Alias*: `*mut CREATE_DISK_MBR`



## winapi::um::winioctl::PDEVICE_TRIM_DESCRIPTOR

*Type Alias*: `*mut DEVICE_TRIM_DESCRIPTOR`



## winapi::um::winioctl::PDISK_EXTENT

*Type Alias*: `*mut DISK_EXTENT`



## winapi::um::winioctl::PDISK_GEOMETRY

*Type Alias*: `*mut DISK_GEOMETRY`



## winapi::um::winioctl::PDISK_PERFORMANCE

*Type Alias*: `*mut DISK_PERFORMANCE`



## winapi::um::winioctl::PDRIVE_LAYOUT_INFORMATION

*Type Alias*: `*mut DRIVE_LAYOUT_INFORMATION`



## winapi::um::winioctl::PDRIVE_LAYOUT_INFORMATION_EX

*Type Alias*: `*mut DRIVE_LAYOUT_INFORMATION_EX`



## winapi::um::winioctl::PDRIVE_LAYOUT_INFORMATION_GPT

*Type Alias*: `*mut DRIVE_LAYOUT_INFORMATION_GPT`



## winapi::um::winioctl::PDRIVE_LAYOUT_INFORMATION_MBR

*Type Alias*: `*mut DRIVE_LAYOUT_INFORMATION_MBR`



## winapi::um::winioctl::PFSCTL_QUERY_FAT_BPB_BUFFER

*Type Alias*: `*mut FSCTL_QUERY_FAT_BPB_BUFFER`



## winapi::um::winioctl::PGET_LENGTH_INFORMATION

*Type Alias*: `*mut GET_LENGTH_INFORMATION`



## winapi::um::winioctl::PMEDIA_TYPE

*Type Alias*: `*mut MEDIA_TYPE`



## winapi::um::winioctl::PMOVE_FILE_DATA

*Type Alias*: `*mut MOVE_FILE_DATA`



## winapi::um::winioctl::PMOVE_FILE_RECORD_DATA

*Type Alias*: `*mut MOVE_FILE_RECORD_DATA`



## winapi::um::winioctl::PNTFS_EXTENDED_VOLUME_DATA

*Type Alias*: `*mut NTFS_EXTENDED_VOLUME_DATA`



## winapi::um::winioctl::PNTFS_FILE_RECORD_INPUT_BUFFER

*Type Alias*: `*mut NTFS_FILE_RECORD_INPUT_BUFFER`



## winapi::um::winioctl::PNTFS_FILE_RECORD_OUTPUT_BUFFER

*Type Alias*: `*mut NTFS_FILE_RECORD_OUTPUT_BUFFER`



## winapi::um::winioctl::PNTFS_VOLUME_DATA_BUFFER

*Type Alias*: `*mut NTFS_VOLUME_DATA_BUFFER`



## winapi::um::winioctl::PPARTITION_INFORMATION

*Type Alias*: `*mut PARTITION_INFORMATION`



## winapi::um::winioctl::PPARTITION_INFORMATION_EX

*Type Alias*: `*mut PARTITION_INFORMATION_EX`



## winapi::um::winioctl::PPARTITION_INFORMATION_GPT

*Type Alias*: `*mut PARTITION_INFORMATION_GPT`



## winapi::um::winioctl::PPARTITION_INFORMATION_MBR

*Type Alias*: `*mut PARTITION_INFORMATION_MBR`



## winapi::um::winioctl::PPATHNAME_BUFFER

*Type Alias*: `*mut PATHNAME_BUFFER`



## winapi::um::winioctl::PREASSIGN_BLOCKS

*Type Alias*: `*mut REASSIGN_BLOCKS`



## winapi::um::winioctl::PREASSIGN_BLOCKS_EX

*Type Alias*: `*mut REASSIGN_BLOCKS_EX`



## winapi::um::winioctl::PREFS_VOLUME_DATA_BUFFER

*Type Alias*: `*mut REFS_VOLUME_DATA_BUFFER`



## winapi::um::winioctl::PRETRIEVAL_POINTERS_BUFFER

*Type Alias*: `*mut RETRIEVAL_POINTERS_BUFFER`



## winapi::um::winioctl::PSET_PARTITION_INFORMATION

*Type Alias*: `*mut SET_PARTITION_INFORMATION`



## winapi::um::winioctl::PSTARTING_LCN_INPUT_BUFFER

*Type Alias*: `*mut STARTING_LCN_INPUT_BUFFER`



## winapi::um::winioctl::PSTARTING_VCN_INPUT_BUFFER

*Type Alias*: `*mut STARTING_VCN_INPUT_BUFFER`



## winapi::um::winioctl::PSTORAGE_DEVICE_NUMBER

*Type Alias*: `*mut STORAGE_DEVICE_NUMBER`



## winapi::um::winioctl::PSTORAGE_DEVICE_NUMBERS

*Type Alias*: `*mut STORAGE_DEVICE_NUMBERS`



## winapi::um::winioctl::PSTORAGE_PROPERTY_ID

*Type Alias*: `*mut STORAGE_PROPERTY_ID`



## winapi::um::winioctl::PSTORAGE_PROPERTY_QUERY

*Type Alias*: `*mut STORAGE_PROPERTY_QUERY`



## winapi::um::winioctl::PSTORAGE_QUERY_TYPE

*Type Alias*: `*mut STORAGE_QUERY_TYPE`



## winapi::um::winioctl::PVERIFY_INFORMATION

*Type Alias*: `*mut VERIFY_INFORMATION`



## winapi::um::winioctl::PVOLUME_BITMAP_BUFFER

*Type Alias*: `*mut VOLUME_BITMAP_BUFFER`



## winapi::um::winioctl::PVOLUME_DISK_EXTENTS

*Type Alias*: `*mut VOLUME_DISK_EXTENTS`



## winapi::um::winioctl::PropertyExistsQuery

*Constant*: `STORAGE_QUERY_TYPE`



## winapi::um::winioctl::PropertyMaskQuery

*Constant*: `STORAGE_QUERY_TYPE`



## winapi::um::winioctl::PropertyQueryMaxDefined

*Constant*: `STORAGE_QUERY_TYPE`



## winapi::um::winioctl::PropertyStandardQuery

*Constant*: `STORAGE_QUERY_TYPE`



## winapi::um::winioctl::REASSIGN_BLOCKS

*Struct*

**Fields:**
- `Reserved: shared::minwindef::WORD`
- `Count: shared::minwindef::WORD`
- `BlockNumber: [shared::minwindef::DWORD; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REASSIGN_BLOCKS`



## winapi::um::winioctl::REASSIGN_BLOCKS_EX

*Struct*

**Fields:**
- `Reserved: shared::minwindef::WORD`
- `Count: shared::minwindef::WORD`
- `BlockNumber: [um::winnt::LARGE_INTEGER; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REASSIGN_BLOCKS_EX`



## winapi::um::winioctl::REFS_VOLUME_DATA_BUFFER

*Struct*

**Fields:**
- `ByteCount: shared::minwindef::DWORD`
- `MajorVersion: shared::minwindef::DWORD`
- `MinorVersion: shared::minwindef::DWORD`
- `BytesPerPhysicalSector: shared::minwindef::DWORD`
- `VolumeSerialNumber: um::winnt::LARGE_INTEGER`
- `NumberSectors: um::winnt::LARGE_INTEGER`
- `TotalClusters: um::winnt::LARGE_INTEGER`
- `FreeClusters: um::winnt::LARGE_INTEGER`
- `TotalReserved: um::winnt::LARGE_INTEGER`
- `BytesPerSector: shared::minwindef::DWORD`
- `BytesPerCluster: shared::minwindef::DWORD`
- `MaximumSizeOfResidentFile: um::winnt::LARGE_INTEGER`
- `Reserved: [um::winnt::LARGE_INTEGER; 10]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REFS_VOLUME_DATA_BUFFER`



## winapi::um::winioctl::RETRIEVAL_POINTERS_BUFFER

*Struct*

**Fields:**
- `ExtentCount: shared::minwindef::DWORD`
- `StartingVcn: um::winnt::LARGE_INTEGER`
- `Extents: [RETRIEVAL_POINTERS_BUFFER_INTERNAL; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RETRIEVAL_POINTERS_BUFFER`



## winapi::um::winioctl::RETRIEVAL_POINTERS_BUFFER_INTERNAL

*Struct*

**Fields:**
- `NextVcn: um::winnt::LARGE_INTEGER`
- `Lcn: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RETRIEVAL_POINTERS_BUFFER_INTERNAL`



## winapi::um::winioctl::RemovableMedia

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::SET_PARTITION_INFORMATION

*Struct*

**Fields:**
- `PartitionType: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SET_PARTITION_INFORMATION`



## winapi::um::winioctl::SET_PARTITION_INFORMATION_EX

*Struct*

**Fields:**
- `PartitionStyle: PARTITION_STYLE`
- `u: SET_PARTITION_INFORMATION_EX_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SET_PARTITION_INFORMATION_EX`



## winapi::um::winioctl::SET_PARTITION_INFORMATION_EX_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Mbr(self: &Self) -> &SET_PARTITION_INFORMATION_MBR`
- `fn Mbr_mut(self: & mut Self) -> & mut SET_PARTITION_INFORMATION_MBR`
- `fn Gpt(self: &Self) -> &SET_PARTITION_INFORMATION_GPT`
- `fn Gpt_mut(self: & mut Self) -> & mut SET_PARTITION_INFORMATION_GPT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SET_PARTITION_INFORMATION_EX_u`



## winapi::um::winioctl::SET_PARTITION_INFORMATION_GPT

*Type Alias*: `PARTITION_INFORMATION_GPT`



## winapi::um::winioctl::SET_PARTITION_INFORMATION_MBR

*Type Alias*: `SET_PARTITION_INFORMATION`



## winapi::um::winioctl::SMART_GET_VERSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::SMART_RCV_DRIVE_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::SMART_SEND_DRIVE_COMMAND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winioctl::STARTING_LCN_INPUT_BUFFER

*Struct*

**Fields:**
- `StartingLcn: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STARTING_LCN_INPUT_BUFFER`



## winapi::um::winioctl::STARTING_VCN_INPUT_BUFFER

*Struct*

**Fields:**
- `StartingVcn: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STARTING_VCN_INPUT_BUFFER`



## winapi::um::winioctl::STORAGE_DEVICE_NUMBER

*Struct*

**Fields:**
- `DeviceType: DEVICE_TYPE`
- `DeviceNumber: shared::minwindef::DWORD`
- `PartitionNumber: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STORAGE_DEVICE_NUMBER`



## winapi::um::winioctl::STORAGE_DEVICE_NUMBERS

*Struct*

**Fields:**
- `NumberOfDevices: shared::minwindef::DWORD`
- `Devices: [STORAGE_DEVICE_NUMBER; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STORAGE_DEVICE_NUMBERS`



## winapi::um::winioctl::STORAGE_PROPERTY_ID

*Type Alias*: `u32`



## winapi::um::winioctl::STORAGE_PROPERTY_QUERY

*Struct*

**Fields:**
- `PropertyId: STORAGE_PROPERTY_ID`
- `QueryType: STORAGE_QUERY_TYPE`
- `AdditionalParameters: [shared::minwindef::BYTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STORAGE_PROPERTY_QUERY`



## winapi::um::winioctl::STORAGE_QUERY_TYPE

*Type Alias*: `u32`



## winapi::um::winioctl::StorageAccessAlignmentProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageAdapterCryptoProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageAdapterPhysicalTopologyProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageAdapterProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageAdapterProtocolSpecificProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageAdapterSerialNumberProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageAdapterTemperatureProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceAttributesProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceCopyOffloadProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceDeviceTelemetryProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceIdProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceIoCapabilityProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceLBProvisioningProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceLocationProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceManagementStatus

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceMediumProductType

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceNumaProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDevicePhysicalTopologyProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDevicePowerProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceProtocolSpecificProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceResiliencyProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceSeekPenaltyProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceTemperatureProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceTrimProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceUniqueIdProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceUnsafeShutdownCount

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceWriteAggregationProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceWriteCacheProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageDeviceZonedDeviceProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::StorageMiniportProperty

*Constant*: `STORAGE_PROPERTY_ID`



## winapi::um::winioctl::Unknown

*Constant*: `MEDIA_TYPE`



## winapi::um::winioctl::VERIFY_INFORMATION

*Struct*

**Fields:**
- `StartingOffset: um::winnt::LARGE_INTEGER`
- `Length: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> VERIFY_INFORMATION`



## winapi::um::winioctl::VOLUME_BITMAP_BUFFER

*Struct*

**Fields:**
- `StartingLcn: um::winnt::LARGE_INTEGER`
- `BitmapSize: um::winnt::LARGE_INTEGER`
- `Buffer: [shared::minwindef::BYTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> VOLUME_BITMAP_BUFFER`



## winapi::um::winioctl::VOLUME_DISK_EXTENTS

*Struct*

**Fields:**
- `NumberOfDiskExtents: shared::minwindef::DWORD`
- `Extents: [DISK_EXTENT; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> VOLUME_DISK_EXTENTS`



## winapi::um::winioctl::WDI_STORAGE_PREDICT_FAILURE_DPS_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winioctl::WMI_DISK_GEOMETRY_GUID

*Constant*: `$crate::shared::guiddef::GUID`



