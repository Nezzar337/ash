//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_conditional_rendering.html>

use crate::vk;

impl crate::ext::conditional_rendering::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBeginConditionalRenderingEXT.html>
    ///
    /// Note: marked in Vulkan Headers as deprecated under
    /// <https://docs.vulkan.org/spec/latest/appendices/legacy.html#legacy-buffer-commands>.
    #[inline]
    pub unsafe fn cmd_begin_conditional_rendering(
        &self,
        command_buffer: vk::CommandBuffer,
        conditional_rendering_begin: &vk::ConditionalRenderingBeginInfoEXT<'_>,
    ) {
        (self.fp.cmd_begin_conditional_rendering_ext)(command_buffer, conditional_rendering_begin)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdEndConditionalRenderingEXT.html>
    #[inline]
    pub unsafe fn cmd_end_conditional_rendering(&self, command_buffer: vk::CommandBuffer) {
        (self.fp.cmd_end_conditional_rendering_ext)(command_buffer)
    }
}
