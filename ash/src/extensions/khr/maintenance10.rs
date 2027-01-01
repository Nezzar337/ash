//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_KHR_maintenance10.html>

use crate::{vk, RawPtr};

impl crate::khr::maintenance10::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdEndRendering2KHR.html>
    #[inline]
    pub unsafe fn cmd_end_rendering2(
        &self,
        command_buffer: vk::CommandBuffer,
        rendering_end_info: Option<&vk::RenderingEndInfoKHR<'_>>,
    ) {
        (self.fp.cmd_end_rendering2_khr)(command_buffer, rendering_end_info.to_raw_ptr())
    }
}
