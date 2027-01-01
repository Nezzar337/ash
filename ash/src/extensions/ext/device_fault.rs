//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_device_fault.html>

use core::ptr;

use crate::{vk, VkResult};

impl crate::ext::device_fault::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetDeviceFaultInfoEXT.html>
    ///
    /// Returns [`vk::Result::SUCCESS`] or [`vk::Result::INCOMPLETE`] on non-error return codes.
    #[inline]
    pub unsafe fn get_device_fault_info(
        &self,
        fault_counts: &mut vk::DeviceFaultCountsEXT<'_>,
        fault_info: Option<&mut vk::DeviceFaultInfoEXT<'_>>,
    ) -> VkResult<vk::Result> {
        let p_fault_info = match fault_info {
            Some(info) => ptr::from_mut(info),
            None => ptr::null_mut(),
        };
        let res = (self.fp.get_device_fault_info_ext)(self.handle, fault_counts, p_fault_info);
        match res {
            vk::Result::SUCCESS | vk::Result::INCOMPLETE => Ok(res),
            err => Err(err),
        }
    }
}
