//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_attachment_feedback_loop_dynamic_state.html>

use crate::vk;

impl crate::ext::attachment_feedback_loop_dynamic_state::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetAttachmentFeedbackLoopEnableEXT.html>
    #[inline]
    pub unsafe fn cmd_set_attachment_feedback_loop_enable(
        &self,
        command_buffer: vk::CommandBuffer,
        aspect_mask: vk::ImageAspectFlags,
    ) {
        (self.fp.cmd_set_attachment_feedback_loop_enable_ext)(command_buffer, aspect_mask)
    }
}
