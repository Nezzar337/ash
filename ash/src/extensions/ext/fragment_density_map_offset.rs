//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_fragment_density_map_offset.html>

use crate::{vk, RawPtr};

impl crate::ext::fragment_density_map_offset::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdEndRendering2EXT.html>
    #[inline]
    pub unsafe fn cmd_end_rendering2(
        &self,
        command_buffer: vk::CommandBuffer,
        rendering_end_info: Option<&vk::RenderingEndInfoKHR<'_>>,
    ) {
        (self.fp.cmd_end_rendering2_ext)(command_buffer, rendering_end_info.to_raw_ptr())
    }
}
