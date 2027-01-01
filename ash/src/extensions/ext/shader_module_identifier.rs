//! <https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_shader_module_identifier.html>

use crate::vk;

impl crate::ext::shader_module_identifier::Device {
    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetShaderModuleIdentifierEXT.html>
    #[inline]
    pub unsafe fn get_shader_module_identifier(
        &self,
        shader_module: vk::ShaderModule,
        identifier: &mut vk::ShaderModuleIdentifierEXT<'_>,
    ) {
        (self.fp.get_shader_module_identifier_ext)(self.handle, shader_module, identifier)
    }

    /// <https://docs.vulkan.org/refpages/latest/refpages/source/vkGetShaderModuleCreateInfoIdentifierEXT.html>
    #[inline]
    pub unsafe fn get_shader_module_create_info_identifier(
        &self,
        create_info: &vk::ShaderModuleCreateInfo<'_>,
        identifier: &mut vk::ShaderModuleIdentifierEXT<'_>,
    ) {
        (self.fp.get_shader_module_create_info_identifier_ext)(self.handle, create_info, identifier)
    }
}
