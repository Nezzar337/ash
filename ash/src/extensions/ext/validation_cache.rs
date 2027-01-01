//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_validation_cache.html>

use crate::{vk, RawPtr, VkResult};
use alloc::vec::Vec;
use core::{mem, ptr};

impl crate::ext::validation_cache::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateValidationCacheEXT.html>
    #[inline]
    pub unsafe fn create_validation_cache(
        &self,
        create_info: &vk::ValidationCacheCreateInfoEXT<'_>,
        allocation_callbacks: Option<&vk::AllocationCallbacks>,
    ) -> VkResult<vk::ValidationCacheEXT> {
        let mut cache = mem::MaybeUninit::uninit();
        (self.fp.create_validation_cache_ext)(
            self.handle,
            create_info,
            allocation_callbacks.to_raw_ptr(),
            cache.as_mut_ptr(),
        )
        .assume_init_on_success(cache)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyValidationCacheEXT.html>
    #[inline]
    pub unsafe fn destroy_validation_cache(
        &self,
        validation_cache: vk::ValidationCacheEXT,
        allocation_callbacks: Option<&vk::AllocationCallbacks>,
    ) {
        (self.fp.destroy_validation_cache_ext)(
            self.handle,
            validation_cache,
            allocation_callbacks.to_raw_ptr(),
        )
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkMergeValidationCachesEXT.html>
    #[inline]
    pub unsafe fn merge_validation_caches(
        &self,
        dst_cache: vk::ValidationCacheEXT,
        src_caches: &[vk::ValidationCacheEXT],
    ) -> VkResult<()> {
        (self.fp.merge_validation_caches_ext)(
            self.handle,
            dst_cache,
            src_caches.len() as u32,
            src_caches.as_ptr(),
        )
        .result()
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetValidationCacheDataEXT.html>
    #[inline]
    pub unsafe fn get_validation_cache_data(
        &self,
        validation_cache: vk::ValidationCacheEXT,
    ) -> VkResult<Vec<u8>> {
        let mut data = Vec::<u8>::new();
        loop {
            let mut data_size = 0usize;
            (self.fp.get_validation_cache_data_ext)(
                self.handle,
                validation_cache,
                &mut data_size,
                ptr::null_mut(),
            )
            .result()?;
            if data_size == 0 {
                return Ok(data);
            }
            data.clear();
            data.reserve(data_size);
            let res = (self.fp.get_validation_cache_data_ext)(
                self.handle,
                validation_cache,
                &mut data_size,
                data.as_mut_ptr().cast(),
            );
            match res {
                vk::Result::SUCCESS => {
                    data.set_len(data_size);
                    return Ok(data);
                }
                vk::Result::INCOMPLETE => continue,
                err => return Err(err),
            }
        }
    }
}
