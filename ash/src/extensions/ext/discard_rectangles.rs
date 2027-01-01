//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_discard_rectangles.html>

use crate::vk;

impl crate::ext::discard_rectangles::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetDiscardRectangleEXT.html>
    #[inline]
    pub unsafe fn cmd_set_discard_rectangle(
        &self,
        command_buffer: vk::CommandBuffer,
        first_discard_rectangle: u32,
        discard_rectangles: &[vk::Rect2D],
    ) {
        (self.fp.cmd_set_discard_rectangle_ext)(
            command_buffer,
            first_discard_rectangle,
            discard_rectangles.len() as u32,
            discard_rectangles.as_ptr(),
        )
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetDiscardRectangleEnableEXT.html>
    #[inline]
    pub unsafe fn cmd_set_discard_rectangle_enable(
        &self,
        command_buffer: vk::CommandBuffer,
        discard_rectangle_enable: bool,
    ) {
        (self.fp.cmd_set_discard_rectangle_enable_ext)(
            command_buffer,
            u32::from(discard_rectangle_enable),
        )
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetDiscardRectangleModeEXT.html>
    #[inline]
    pub unsafe fn cmd_set_discard_rectangle_mode(
        &self,
        command_buffer: vk::CommandBuffer,
        discard_rectangle_mode: vk::DiscardRectangleModeEXT,
    ) {
        (self.fp.cmd_set_discard_rectangle_mode_ext)(command_buffer, discard_rectangle_mode)
    }
}
