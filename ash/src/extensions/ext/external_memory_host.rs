//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_external_memory_host.html>

use crate::{vk, VkResult};
use core::ffi::c_void;

impl crate::ext::external_memory_host::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetMemoryHostPointerPropertiesEXT.html>
    #[inline]
    pub unsafe fn get_memory_host_pointer_properties(
        &self,
        handle_type: vk::ExternalMemoryHandleTypeFlags,
        host_pointer: *const c_void,
        memory_host_pointer_properties: &mut vk::MemoryHostPointerPropertiesEXT<'_>,
    ) -> VkResult<()> {
        (self.fp.get_memory_host_pointer_properties_ext)(
            self.handle,
            handle_type,
            host_pointer,
            memory_host_pointer_properties,
        )
        .result()
    }
}
