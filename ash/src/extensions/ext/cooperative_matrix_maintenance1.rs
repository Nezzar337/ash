//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_cooperative_matrix_maintenance1.html>

use crate::{vk, VkResult};
use core::ptr;

impl crate::ext::cooperative_matrix_maintenance1::Instance {
    /// Retrieve the number of elements to pass to [`get_physical_device_cooperative_matrix_properties2()`][Self::get_physical_device_cooperative_matrix_properties2()].
    ///
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceCooperativeMatrixProperties2EXT.html>
    #[inline]
    pub unsafe fn get_physical_device_cooperative_matrix_properties2_len(
        &self,
        physical_device: vk::PhysicalDevice,
        cooperative_matrix_info: &vk::PhysicalDeviceCooperativeMatrixInfo2EXT<'_>,
    ) -> VkResult<usize> {
        let mut count = 0u32;
        (self
            .fp
            .get_physical_device_cooperative_matrix_properties2_ext)(
            physical_device,
            cooperative_matrix_info,
            &mut count,
            ptr::null_mut(),
        )
        .result()?;
        Ok(count as usize)
    }

    /// Returns `(written_count, status)` where `status` is [`vk::Result::SUCCESS`] or
    /// [`vk::Result::INCOMPLETE`] on non-error return codes.
    ///
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceCooperativeMatrixProperties2EXT.html>
    #[inline]
    pub unsafe fn get_physical_device_cooperative_matrix_properties2(
        &self,
        physical_device: vk::PhysicalDevice,
        cooperative_matrix_info: &vk::PhysicalDeviceCooperativeMatrixInfo2EXT<'_>,
        properties: &mut [vk::CooperativeMatrixProperties2EXT<'_>],
    ) -> VkResult<(usize, vk::Result)> {
        let mut count = properties.len() as u32;
        let res = (self
            .fp
            .get_physical_device_cooperative_matrix_properties2_ext)(
            physical_device,
            cooperative_matrix_info,
            &mut count,
            properties.as_mut_ptr(),
        );
        match res {
            vk::Result::SUCCESS | vk::Result::INCOMPLETE => Ok((count as usize, res)),
            err => Err(err),
        }
    }
}
