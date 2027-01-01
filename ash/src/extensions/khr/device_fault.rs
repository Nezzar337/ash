//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_KHR_device_fault.html>

use core::ptr;

use crate::{vk, VkResult};

impl crate::khr::device_fault::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetDeviceFaultReportsKHR.html>
    ///
    /// Returns [`vk::Result::SUCCESS`], [`vk::Result::INCOMPLETE`], or [`vk::Result::TIMEOUT`]
    /// on non-error return codes.
    #[inline]
    pub unsafe fn get_device_fault_reports(
        &self,
        timeout: u64,
        fault_counts: Option<&mut u32>,
        fault_info: Option<&mut [vk::DeviceFaultInfoKHR<'_>]>,
    ) -> VkResult<vk::Result> {
        let p_fault_info = match (fault_counts.as_deref(), fault_info) {
            (Some(count), Some(info)) => {
                assert!(*count as usize <= info.len());
                info.as_mut_ptr()
            }
            (None, Some(_)) => panic!("fault_counts must be Some when fault_info is Some"),
            (_, None) => ptr::null_mut(),
        };
        let p_fault_counts = match fault_counts {
            Some(count) => ptr::from_mut(count),
            None => ptr::null_mut(),
        };
        let res = (self.fp.get_device_fault_reports_khr)(
            self.handle,
            timeout,
            p_fault_counts,
            p_fault_info,
        );
        match res {
            vk::Result::SUCCESS | vk::Result::INCOMPLETE | vk::Result::TIMEOUT => Ok(res),
            err => Err(err),
        }
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetDeviceFaultDebugInfoKHR.html>
    ///
    /// Returns [`vk::Result::SUCCESS`] or [`vk::Result::INCOMPLETE`] on non-error return codes.
    #[inline]
    pub unsafe fn get_device_fault_debug_info(
        &self,
        debug_info: &mut vk::DeviceFaultDebugInfoKHR<'_>,
    ) -> VkResult<vk::Result> {
        let res = (self.fp.get_device_fault_debug_info_khr)(self.handle, debug_info);
        match res {
            vk::Result::SUCCESS | vk::Result::INCOMPLETE => Ok(res),
            err => Err(err),
        }
    }
}
