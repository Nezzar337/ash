//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_memory_decompression.html>

use crate::vk;

impl crate::ext::memory_decompression::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDecompressMemoryEXT.html>
    #[inline]
    pub unsafe fn cmd_decompress_memory(
        &self,
        command_buffer: vk::CommandBuffer,
        decompress_memory_info: &vk::DecompressMemoryInfoEXT<'_>,
    ) {
        (self.fp.cmd_decompress_memory_ext)(command_buffer, decompress_memory_info)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDecompressMemoryIndirectCountEXT.html>
    #[inline]
    pub unsafe fn cmd_decompress_memory_indirect_count(
        &self,
        command_buffer: vk::CommandBuffer,
        decompression_method: vk::MemoryDecompressionMethodFlagsEXT,
        indirect_commands_address: vk::DeviceAddress,
        indirect_commands_count_address: vk::DeviceAddress,
        max_decompression_count: u32,
        stride: u32,
    ) {
        (self.fp.cmd_decompress_memory_indirect_count_ext)(
            command_buffer,
            decompression_method,
            indirect_commands_address,
            indirect_commands_count_address,
            max_decompression_count,
            stride,
        )
    }
}
