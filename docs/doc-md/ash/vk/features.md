**ash > vk > features**

# Module: vk::features

## Contents

**Type Aliases**

- [`PFN_vkAllocateCommandBuffers`](#pfn_vkallocatecommandbuffers)
- [`PFN_vkAllocateDescriptorSets`](#pfn_vkallocatedescriptorsets)
- [`PFN_vkAllocateMemory`](#pfn_vkallocatememory)
- [`PFN_vkBeginCommandBuffer`](#pfn_vkbegincommandbuffer)
- [`PFN_vkBindBufferMemory`](#pfn_vkbindbuffermemory)
- [`PFN_vkBindImageMemory`](#pfn_vkbindimagememory)
- [`PFN_vkCmdBeginQuery`](#pfn_vkcmdbeginquery)
- [`PFN_vkCmdBeginRenderPass`](#pfn_vkcmdbeginrenderpass)
- [`PFN_vkCmdBindDescriptorSets`](#pfn_vkcmdbinddescriptorsets)
- [`PFN_vkCmdBindIndexBuffer`](#pfn_vkcmdbindindexbuffer)
- [`PFN_vkCmdBindPipeline`](#pfn_vkcmdbindpipeline)
- [`PFN_vkCmdBindVertexBuffers`](#pfn_vkcmdbindvertexbuffers)
- [`PFN_vkCmdBlitImage`](#pfn_vkcmdblitimage)
- [`PFN_vkCmdClearAttachments`](#pfn_vkcmdclearattachments)
- [`PFN_vkCmdClearColorImage`](#pfn_vkcmdclearcolorimage)
- [`PFN_vkCmdClearDepthStencilImage`](#pfn_vkcmdcleardepthstencilimage)
- [`PFN_vkCmdCopyBuffer`](#pfn_vkcmdcopybuffer)
- [`PFN_vkCmdCopyBufferToImage`](#pfn_vkcmdcopybuffertoimage)
- [`PFN_vkCmdCopyImage`](#pfn_vkcmdcopyimage)
- [`PFN_vkCmdCopyImageToBuffer`](#pfn_vkcmdcopyimagetobuffer)
- [`PFN_vkCmdCopyQueryPoolResults`](#pfn_vkcmdcopyquerypoolresults)
- [`PFN_vkCmdDispatch`](#pfn_vkcmddispatch)
- [`PFN_vkCmdDispatchIndirect`](#pfn_vkcmddispatchindirect)
- [`PFN_vkCmdDraw`](#pfn_vkcmddraw)
- [`PFN_vkCmdDrawIndexed`](#pfn_vkcmddrawindexed)
- [`PFN_vkCmdDrawIndexedIndirect`](#pfn_vkcmddrawindexedindirect)
- [`PFN_vkCmdDrawIndirect`](#pfn_vkcmddrawindirect)
- [`PFN_vkCmdEndQuery`](#pfn_vkcmdendquery)
- [`PFN_vkCmdEndRenderPass`](#pfn_vkcmdendrenderpass)
- [`PFN_vkCmdExecuteCommands`](#pfn_vkcmdexecutecommands)
- [`PFN_vkCmdFillBuffer`](#pfn_vkcmdfillbuffer)
- [`PFN_vkCmdNextSubpass`](#pfn_vkcmdnextsubpass)
- [`PFN_vkCmdPipelineBarrier`](#pfn_vkcmdpipelinebarrier)
- [`PFN_vkCmdPushConstants`](#pfn_vkcmdpushconstants)
- [`PFN_vkCmdResetEvent`](#pfn_vkcmdresetevent)
- [`PFN_vkCmdResetQueryPool`](#pfn_vkcmdresetquerypool)
- [`PFN_vkCmdResolveImage`](#pfn_vkcmdresolveimage)
- [`PFN_vkCmdSetBlendConstants`](#pfn_vkcmdsetblendconstants)
- [`PFN_vkCmdSetDepthBias`](#pfn_vkcmdsetdepthbias)
- [`PFN_vkCmdSetDepthBounds`](#pfn_vkcmdsetdepthbounds)
- [`PFN_vkCmdSetEvent`](#pfn_vkcmdsetevent)
- [`PFN_vkCmdSetLineWidth`](#pfn_vkcmdsetlinewidth)
- [`PFN_vkCmdSetScissor`](#pfn_vkcmdsetscissor)
- [`PFN_vkCmdSetStencilCompareMask`](#pfn_vkcmdsetstencilcomparemask)
- [`PFN_vkCmdSetStencilReference`](#pfn_vkcmdsetstencilreference)
- [`PFN_vkCmdSetStencilWriteMask`](#pfn_vkcmdsetstencilwritemask)
- [`PFN_vkCmdSetViewport`](#pfn_vkcmdsetviewport)
- [`PFN_vkCmdUpdateBuffer`](#pfn_vkcmdupdatebuffer)
- [`PFN_vkCmdWaitEvents`](#pfn_vkcmdwaitevents)
- [`PFN_vkCmdWriteTimestamp`](#pfn_vkcmdwritetimestamp)
- [`PFN_vkCreateBuffer`](#pfn_vkcreatebuffer)
- [`PFN_vkCreateBufferView`](#pfn_vkcreatebufferview)
- [`PFN_vkCreateCommandPool`](#pfn_vkcreatecommandpool)
- [`PFN_vkCreateComputePipelines`](#pfn_vkcreatecomputepipelines)
- [`PFN_vkCreateDescriptorPool`](#pfn_vkcreatedescriptorpool)
- [`PFN_vkCreateDescriptorSetLayout`](#pfn_vkcreatedescriptorsetlayout)
- [`PFN_vkCreateDevice`](#pfn_vkcreatedevice)
- [`PFN_vkCreateEvent`](#pfn_vkcreateevent)
- [`PFN_vkCreateFence`](#pfn_vkcreatefence)
- [`PFN_vkCreateFramebuffer`](#pfn_vkcreateframebuffer)
- [`PFN_vkCreateGraphicsPipelines`](#pfn_vkcreategraphicspipelines)
- [`PFN_vkCreateImage`](#pfn_vkcreateimage)
- [`PFN_vkCreateImageView`](#pfn_vkcreateimageview)
- [`PFN_vkCreateInstance`](#pfn_vkcreateinstance)
- [`PFN_vkCreatePipelineCache`](#pfn_vkcreatepipelinecache)
- [`PFN_vkCreatePipelineLayout`](#pfn_vkcreatepipelinelayout)
- [`PFN_vkCreateQueryPool`](#pfn_vkcreatequerypool)
- [`PFN_vkCreateRenderPass`](#pfn_vkcreaterenderpass)
- [`PFN_vkCreateSampler`](#pfn_vkcreatesampler)
- [`PFN_vkCreateSemaphore`](#pfn_vkcreatesemaphore)
- [`PFN_vkCreateShaderModule`](#pfn_vkcreateshadermodule)
- [`PFN_vkDestroyBuffer`](#pfn_vkdestroybuffer)
- [`PFN_vkDestroyBufferView`](#pfn_vkdestroybufferview)
- [`PFN_vkDestroyCommandPool`](#pfn_vkdestroycommandpool)
- [`PFN_vkDestroyDescriptorPool`](#pfn_vkdestroydescriptorpool)
- [`PFN_vkDestroyDescriptorSetLayout`](#pfn_vkdestroydescriptorsetlayout)
- [`PFN_vkDestroyDevice`](#pfn_vkdestroydevice)
- [`PFN_vkDestroyEvent`](#pfn_vkdestroyevent)
- [`PFN_vkDestroyFence`](#pfn_vkdestroyfence)
- [`PFN_vkDestroyFramebuffer`](#pfn_vkdestroyframebuffer)
- [`PFN_vkDestroyImage`](#pfn_vkdestroyimage)
- [`PFN_vkDestroyImageView`](#pfn_vkdestroyimageview)
- [`PFN_vkDestroyInstance`](#pfn_vkdestroyinstance)
- [`PFN_vkDestroyPipeline`](#pfn_vkdestroypipeline)
- [`PFN_vkDestroyPipelineCache`](#pfn_vkdestroypipelinecache)
- [`PFN_vkDestroyPipelineLayout`](#pfn_vkdestroypipelinelayout)
- [`PFN_vkDestroyQueryPool`](#pfn_vkdestroyquerypool)
- [`PFN_vkDestroyRenderPass`](#pfn_vkdestroyrenderpass)
- [`PFN_vkDestroySampler`](#pfn_vkdestroysampler)
- [`PFN_vkDestroySemaphore`](#pfn_vkdestroysemaphore)
- [`PFN_vkDestroyShaderModule`](#pfn_vkdestroyshadermodule)
- [`PFN_vkDeviceWaitIdle`](#pfn_vkdevicewaitidle)
- [`PFN_vkEndCommandBuffer`](#pfn_vkendcommandbuffer)
- [`PFN_vkEnumerateDeviceExtensionProperties`](#pfn_vkenumeratedeviceextensionproperties)
- [`PFN_vkEnumerateDeviceLayerProperties`](#pfn_vkenumeratedevicelayerproperties)
- [`PFN_vkEnumerateInstanceExtensionProperties`](#pfn_vkenumerateinstanceextensionproperties)
- [`PFN_vkEnumerateInstanceLayerProperties`](#pfn_vkenumerateinstancelayerproperties)
- [`PFN_vkEnumerateInstanceVersion`](#pfn_vkenumerateinstanceversion)
- [`PFN_vkEnumeratePhysicalDevices`](#pfn_vkenumeratephysicaldevices)
- [`PFN_vkFlushMappedMemoryRanges`](#pfn_vkflushmappedmemoryranges)
- [`PFN_vkFreeCommandBuffers`](#pfn_vkfreecommandbuffers)
- [`PFN_vkFreeDescriptorSets`](#pfn_vkfreedescriptorsets)
- [`PFN_vkFreeMemory`](#pfn_vkfreememory)
- [`PFN_vkGetBufferMemoryRequirements`](#pfn_vkgetbuffermemoryrequirements)
- [`PFN_vkGetDeviceMemoryCommitment`](#pfn_vkgetdevicememorycommitment)
- [`PFN_vkGetDeviceProcAddr`](#pfn_vkgetdeviceprocaddr)
- [`PFN_vkGetDeviceQueue`](#pfn_vkgetdevicequeue)
- [`PFN_vkGetDeviceQueue2`](#pfn_vkgetdevicequeue2)
- [`PFN_vkGetEventStatus`](#pfn_vkgeteventstatus)
- [`PFN_vkGetFenceStatus`](#pfn_vkgetfencestatus)
- [`PFN_vkGetImageMemoryRequirements`](#pfn_vkgetimagememoryrequirements)
- [`PFN_vkGetImageSparseMemoryRequirements`](#pfn_vkgetimagesparsememoryrequirements)
- [`PFN_vkGetImageSubresourceLayout`](#pfn_vkgetimagesubresourcelayout)
- [`PFN_vkGetInstanceProcAddr`](#pfn_vkgetinstanceprocaddr)
- [`PFN_vkGetPhysicalDeviceFeatures`](#pfn_vkgetphysicaldevicefeatures)
- [`PFN_vkGetPhysicalDeviceFormatProperties`](#pfn_vkgetphysicaldeviceformatproperties)
- [`PFN_vkGetPhysicalDeviceImageFormatProperties`](#pfn_vkgetphysicaldeviceimageformatproperties)
- [`PFN_vkGetPhysicalDeviceMemoryProperties`](#pfn_vkgetphysicaldevicememoryproperties)
- [`PFN_vkGetPhysicalDeviceProperties`](#pfn_vkgetphysicaldeviceproperties)
- [`PFN_vkGetPhysicalDeviceQueueFamilyProperties`](#pfn_vkgetphysicaldevicequeuefamilyproperties)
- [`PFN_vkGetPhysicalDeviceSparseImageFormatProperties`](#pfn_vkgetphysicaldevicesparseimageformatproperties)
- [`PFN_vkGetPipelineCacheData`](#pfn_vkgetpipelinecachedata)
- [`PFN_vkGetQueryPoolResults`](#pfn_vkgetquerypoolresults)
- [`PFN_vkGetRenderAreaGranularity`](#pfn_vkgetrenderareagranularity)
- [`PFN_vkInvalidateMappedMemoryRanges`](#pfn_vkinvalidatemappedmemoryranges)
- [`PFN_vkMapMemory`](#pfn_vkmapmemory)
- [`PFN_vkMergePipelineCaches`](#pfn_vkmergepipelinecaches)
- [`PFN_vkQueueBindSparse`](#pfn_vkqueuebindsparse)
- [`PFN_vkQueueSubmit`](#pfn_vkqueuesubmit)
- [`PFN_vkQueueWaitIdle`](#pfn_vkqueuewaitidle)
- [`PFN_vkResetCommandBuffer`](#pfn_vkresetcommandbuffer)
- [`PFN_vkResetCommandPool`](#pfn_vkresetcommandpool)
- [`PFN_vkResetDescriptorPool`](#pfn_vkresetdescriptorpool)
- [`PFN_vkResetEvent`](#pfn_vkresetevent)
- [`PFN_vkResetFences`](#pfn_vkresetfences)
- [`PFN_vkSetEvent`](#pfn_vksetevent)
- [`PFN_vkUnmapMemory`](#pfn_vkunmapmemory)
- [`PFN_vkUpdateDescriptorSets`](#pfn_vkupdatedescriptorsets)
- [`PFN_vkWaitForFences`](#pfn_vkwaitforfences)

---

## ash::vk::features::PFN_vkAllocateCommandBuffers

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkAllocateDescriptorSets

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkAllocateMemory

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkBeginCommandBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkBindBufferMemory

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkBindImageMemory

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdBeginQuery

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdBeginRenderPass

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdBindDescriptorSets

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdBindIndexBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdBindPipeline

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdBindVertexBuffers

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdBlitImage

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdClearAttachments

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdClearColorImage

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdClearDepthStencilImage

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdCopyBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdCopyBufferToImage

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdCopyImage

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdCopyImageToBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdCopyQueryPoolResults

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdDispatch

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdDispatchIndirect

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdDraw

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdDrawIndexed

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdDrawIndexedIndirect

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdDrawIndirect

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdEndQuery

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdEndRenderPass

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdExecuteCommands

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdFillBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdNextSubpass

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdPipelineBarrier

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdPushConstants

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdResetEvent

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdResetQueryPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdResolveImage

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetBlendConstants

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetDepthBias

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetDepthBounds

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetEvent

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetLineWidth

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetScissor

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetStencilCompareMask

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetStencilReference

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetStencilWriteMask

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdSetViewport

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdUpdateBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdWaitEvents

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCmdWriteTimestamp

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateBufferView

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateCommandPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateComputePipelines

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateDescriptorPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateDescriptorSetLayout

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateDevice

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateEvent

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateFence

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateFramebuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateGraphicsPipelines

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateImage

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateImageView

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateInstance

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreatePipelineCache

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreatePipelineLayout

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateQueryPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateRenderPass

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateSampler

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateSemaphore

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkCreateShaderModule

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyBufferView

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyCommandPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyDescriptorPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyDescriptorSetLayout

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyDevice

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyEvent

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyFence

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyFramebuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyImage

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyImageView

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyInstance

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyPipeline

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyPipelineCache

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyPipelineLayout

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyQueryPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyRenderPass

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroySampler

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroySemaphore

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDestroyShaderModule

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkDeviceWaitIdle

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkEndCommandBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkEnumerateDeviceExtensionProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkEnumerateDeviceLayerProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkEnumerateInstanceExtensionProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkEnumerateInstanceLayerProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkEnumerateInstanceVersion

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkEnumeratePhysicalDevices

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkFlushMappedMemoryRanges

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkFreeCommandBuffers

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkFreeDescriptorSets

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkFreeMemory

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetBufferMemoryRequirements

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetDeviceMemoryCommitment

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetDeviceProcAddr

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetDeviceQueue

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetDeviceQueue2

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetEventStatus

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetFenceStatus

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetImageMemoryRequirements

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetImageSparseMemoryRequirements

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetImageSubresourceLayout

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetInstanceProcAddr

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetPhysicalDeviceFeatures

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetPhysicalDeviceFormatProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetPhysicalDeviceImageFormatProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetPhysicalDeviceMemoryProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetPhysicalDeviceProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetPhysicalDeviceQueueFamilyProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetPhysicalDeviceSparseImageFormatProperties

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetPipelineCacheData

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetQueryPoolResults

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkGetRenderAreaGranularity

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkInvalidateMappedMemoryRanges

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkMapMemory

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkMergePipelineCaches

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkQueueBindSparse

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkQueueSubmit

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkQueueWaitIdle

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkResetCommandBuffer

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkResetCommandPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkResetDescriptorPool

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkResetEvent

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkResetFences

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkSetEvent

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkUnmapMemory

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkUpdateDescriptorSets

*Type Alias*: `fn(...)`



## ash::vk::features::PFN_vkWaitForFences

*Type Alias*: `fn(...)`



