//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_pageable_device_local_memory.html>

use crate::vk;

impl crate::ext::pageable_device_local_memory::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkSetDeviceMemoryPriorityEXT.html>
    #[inline]
    pub unsafe fn set_device_memory_priority(&self, memory: vk::DeviceMemory, priority: f32) {
        (self.fp.set_device_memory_priority_ext)(self.handle, memory, priority)
    }
}
