//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_KHR_copy_memory_indirect.html>

use crate::vk;

impl crate::khr::copy_memory_indirect::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyMemoryIndirectKHR.html>
    #[inline]
    pub unsafe fn cmd_copy_memory_indirect(
        &self,
        command_buffer: vk::CommandBuffer,
        copy_memory_indirect_info: &vk::CopyMemoryIndirectInfoKHR<'_>,
    ) {
        (self.fp.cmd_copy_memory_indirect_khr)(command_buffer, copy_memory_indirect_info)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyMemoryToImageIndirectKHR.html>
    #[inline]
    pub unsafe fn cmd_copy_memory_to_image_indirect(
        &self,
        command_buffer: vk::CommandBuffer,
        copy_memory_to_image_indirect_info: &vk::CopyMemoryToImageIndirectInfoKHR<'_>,
    ) {
        (self.fp.cmd_copy_memory_to_image_indirect_khr)(
            command_buffer,
            copy_memory_to_image_indirect_info,
        )
    }
}
