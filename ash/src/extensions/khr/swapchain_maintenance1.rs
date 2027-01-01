//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_KHR_swapchain_maintenance1.html>

use crate::{vk, VkResult};

impl crate::khr::swapchain_maintenance1::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkReleaseSwapchainImagesKHR.html>
    #[inline]
    pub unsafe fn release_swapchain_images(
        &self,
        release_info: &vk::ReleaseSwapchainImagesInfoKHR<'_>,
    ) -> VkResult<()> {
        (self.fp.release_swapchain_images_khr)(self.handle, release_info).result()
    }
}
