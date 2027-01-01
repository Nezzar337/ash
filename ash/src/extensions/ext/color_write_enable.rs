//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_color_write_enable.html>

use crate::vk;

impl crate::ext::color_write_enable::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetColorWriteEnableEXT.html>
    #[inline]
    pub unsafe fn cmd_set_color_write_enable(
        &self,
        command_buffer: vk::CommandBuffer,
        color_write_enables: &[vk::Bool32],
    ) {
        (self.fp.cmd_set_color_write_enable_ext)(
            command_buffer,
            color_write_enables.len() as u32,
            color_write_enables.as_ptr(),
        )
    }
}
