//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_multi_draw.html>

use crate::{vk, RawPtr};

impl crate::ext::multi_draw::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDrawMultiEXT.html>
    #[inline]
    pub unsafe fn cmd_draw_multi(
        &self,
        command_buffer: vk::CommandBuffer,
        vertex_info: &[vk::MultiDrawInfoEXT],
        instance_count: u32,
        first_instance: u32,
        stride: u32,
    ) {
        (self.fp.cmd_draw_multi_ext)(
            command_buffer,
            vertex_info.len() as u32,
            vertex_info.as_ptr(),
            instance_count,
            first_instance,
            stride,
        )
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDrawMultiIndexedEXT.html>
    #[inline]
    pub unsafe fn cmd_draw_multi_indexed(
        &self,
        command_buffer: vk::CommandBuffer,
        index_info: &[vk::MultiDrawIndexedInfoEXT],
        instance_count: u32,
        first_instance: u32,
        stride: u32,
        vertex_offset: Option<&i32>,
    ) {
        (self.fp.cmd_draw_multi_indexed_ext)(
            command_buffer,
            index_info.len() as u32,
            index_info.as_ptr(),
            instance_count,
            first_instance,
            stride,
            vertex_offset.to_raw_ptr(),
        )
    }
}
