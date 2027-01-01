//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_depth_bias_control.html>

use crate::vk;

impl crate::ext::depth_bias_control::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetDepthBias2EXT.html>
    #[inline]
    pub unsafe fn cmd_set_depth_bias2(
        &self,
        command_buffer: vk::CommandBuffer,
        depth_bias_info: &vk::DepthBiasInfoEXT<'_>,
    ) {
        (self.fp.cmd_set_depth_bias2_ext)(command_buffer, depth_bias_info)
    }
}
