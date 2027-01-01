//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_primitive_restart_index.html>

use crate::vk;

impl crate::ext::primitive_restart_index::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetPrimitiveRestartIndexEXT.html>
    #[inline]
    pub unsafe fn cmd_set_primitive_restart_index(
        &self,
        command_buffer: vk::CommandBuffer,
        primitive_restart_index: u32,
    ) {
        (self.fp.cmd_set_primitive_restart_index_ext)(command_buffer, primitive_restart_index)
    }
}
