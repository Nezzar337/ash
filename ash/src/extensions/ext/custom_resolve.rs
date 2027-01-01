//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_custom_resolve.html>

use crate::{vk, RawPtr};

impl crate::ext::custom_resolve::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBeginCustomResolveEXT.html>
    #[inline]
    pub unsafe fn cmd_begin_custom_resolve(
        &self,
        command_buffer: vk::CommandBuffer,
        begin_custom_resolve_info: Option<&vk::BeginCustomResolveInfoEXT<'_>>,
    ) {
        (self.fp.cmd_begin_custom_resolve_ext)(
            command_buffer,
            begin_custom_resolve_info.to_raw_ptr(),
        )
    }
}
