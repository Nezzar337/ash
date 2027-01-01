//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_cooperative_vector.html>

use crate::{vk, VkResult};
use core::ptr;

impl crate::ext::cooperative_vector::Instance {
    /// Retrieve the number of elements to pass to [`get_physical_device_cooperative_vector_properties()`][Self::get_physical_device_cooperative_vector_properties()].
    ///
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceCooperativeVectorPropertiesEXT.html>
    #[inline]
    pub unsafe fn get_physical_device_cooperative_vector_properties_len(
        &self,
        physical_device: vk::PhysicalDevice,
    ) -> VkResult<usize> {
        let mut count = 0u32;
        (self
            .fp
            .get_physical_device_cooperative_vector_properties_ext)(
            physical_device,
            &mut count,
            ptr::null_mut(),
        )
        .result()?;
        Ok(count as usize)
    }

    /// Returns `(written_count, status)` where `status` is [`vk::Result::SUCCESS`] or
    /// [`vk::Result::INCOMPLETE`] on non-error return codes.
    ///
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceCooperativeVectorPropertiesEXT.html>
    #[inline]
    pub unsafe fn get_physical_device_cooperative_vector_properties(
        &self,
        physical_device: vk::PhysicalDevice,
        properties: &mut [vk::CooperativeVectorPropertiesEXT<'_>],
    ) -> VkResult<(usize, vk::Result)> {
        let mut count = properties.len() as u32;
        let res = (self
            .fp
            .get_physical_device_cooperative_vector_properties_ext)(
            physical_device,
            &mut count,
            properties.as_mut_ptr(),
        );
        match res {
            vk::Result::SUCCESS | vk::Result::INCOMPLETE => Ok((count as usize, res)),
            err => Err(err),
        }
    }
}

impl crate::ext::cooperative_vector::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkConvertCooperativeVectorMatrixEXT.html>
    #[inline]
    pub unsafe fn convert_cooperative_vector_matrix(
        &self,
        info: &vk::ConvertCooperativeVectorMatrixInfoEXT<'_>,
    ) -> VkResult<()> {
        (self.fp.convert_cooperative_vector_matrix_ext)(self.handle, info).result()
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdConvertCooperativeVectorMatrixEXT.html>
    #[inline]
    pub unsafe fn cmd_convert_cooperative_vector_matrix(
        &self,
        command_buffer: vk::CommandBuffer,
        infos: &[vk::ConvertCooperativeVectorMatrixInfoEXT<'_>],
    ) {
        (self.fp.cmd_convert_cooperative_vector_matrix_ext)(
            command_buffer,
            infos.len() as u32,
            infos.as_ptr(),
        )
    }
}
