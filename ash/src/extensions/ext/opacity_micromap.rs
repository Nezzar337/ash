//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_opacity_micromap.html>

use crate::vk;
use crate::RawPtr;
use crate::VkResult;
use core::mem;

impl crate::ext::opacity_micromap::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateMicromapEXT.html>
    #[inline]
    pub unsafe fn create_micromap(
        &self,
        create_info: &vk::MicromapCreateInfoEXT<'_>,
        allocation_callbacks: Option<&vk::AllocationCallbacks>,
    ) -> VkResult<vk::MicromapEXT> {
        let mut micromap = mem::MaybeUninit::uninit();
        (self.fp.create_micromap_ext)(
            self.handle,
            create_info,
            allocation_callbacks.to_raw_ptr(),
            micromap.as_mut_ptr(),
        )
        .assume_init_on_success(micromap)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyMicromapEXT.html>
    #[inline]
    pub unsafe fn destroy_micromap(
        &self,
        micromap: vk::MicromapEXT,
        allocation_callbacks: Option<&vk::AllocationCallbacks>,
    ) {
        (self.fp.destroy_micromap_ext)(self.handle, micromap, allocation_callbacks.to_raw_ptr())
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBuildMicromapsEXT.html>
    #[inline]
    pub unsafe fn cmd_build_micromaps(
        &self,
        command_buffer: vk::CommandBuffer,
        infos: &[vk::MicromapBuildInfoEXT<'_>],
    ) {
        (self.fp.cmd_build_micromaps_ext)(command_buffer, infos.len() as u32, infos.as_ptr())
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyMicromapEXT.html>
    #[inline]
    pub unsafe fn cmd_copy_micromap(
        &self,
        command_buffer: vk::CommandBuffer,
        info: &vk::CopyMicromapInfoEXT<'_>,
    ) {
        (self.fp.cmd_copy_micromap_ext)(command_buffer, info)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyMicromapToMemoryEXT.html>
    #[inline]
    pub unsafe fn cmd_copy_micromap_to_memory(
        &self,
        command_buffer: vk::CommandBuffer,
        info: &vk::CopyMicromapToMemoryInfoEXT<'_>,
    ) {
        (self.fp.cmd_copy_micromap_to_memory_ext)(command_buffer, info)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyMemoryToMicromapEXT.html>
    #[inline]
    pub unsafe fn cmd_copy_memory_to_micromap(
        &self,
        command_buffer: vk::CommandBuffer,
        info: &vk::CopyMemoryToMicromapInfoEXT<'_>,
    ) {
        (self.fp.cmd_copy_memory_to_micromap_ext)(command_buffer, info)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdWriteMicromapsPropertiesEXT.html>
    #[inline]
    pub unsafe fn cmd_write_micromaps_properties(
        &self,
        command_buffer: vk::CommandBuffer,
        micromaps: &[vk::MicromapEXT],
        query_type: vk::QueryType,
        query_pool: vk::QueryPool,
        first_query: u32,
    ) {
        (self.fp.cmd_write_micromaps_properties_ext)(
            command_buffer,
            micromaps.len() as u32,
            micromaps.as_ptr(),
            query_type,
            query_pool,
            first_query,
        )
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetDeviceMicromapCompatibilityEXT.html>
    #[inline]
    pub unsafe fn get_device_micromap_compatibility(
        &self,
        version_info: &vk::MicromapVersionInfoEXT<'_>,
    ) -> vk::AccelerationStructureCompatibilityKHR {
        let mut compatibility = mem::MaybeUninit::uninit();
        (self.fp.get_device_micromap_compatibility_ext)(
            self.handle,
            version_info,
            compatibility.as_mut_ptr(),
        );
        compatibility.assume_init()
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetMicromapBuildSizesEXT.html>
    #[inline]
    pub unsafe fn get_micromap_build_sizes(
        &self,
        build_type: vk::AccelerationStructureBuildTypeKHR,
        build_info: &vk::MicromapBuildInfoEXT<'_>,
        size_info: &mut vk::MicromapBuildSizesInfoEXT<'_>,
    ) {
        (self.fp.get_micromap_build_sizes_ext)(self.handle, build_type, build_info, size_info)
    }
}
