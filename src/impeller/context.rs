//! Impeller Context wrapper

use std::ffi::c_void;
use std::ptr;

use super::sys::{self, ImpellerContextVulkanInfo, ImpellerContextVulkanSettings, IMPELLER_VERSION};

/// An Impeller graphics context.
///
/// Contexts are platform and client-rendering-API specific.
/// They are expensive to create, so most applications should create only one.
pub struct Context {
    raw: sys::ImpellerContext,
}

unsafe impl Send for Context {}
unsafe impl Sync for Context {}

impl Context {
    /// Create a new Vulkan context with the given settings.
    pub fn new_vulkan(settings: &VulkanSettings) -> Result<Self, String> {
        let raw_settings = ImpellerContextVulkanSettings {
            user_data: settings.user_data,
            proc_address_callback: settings.proc_address_callback,
            enable_vulkan_validation: settings.enable_vulkan_validation,
        };

        let raw = unsafe { sys::ImpellerContextCreateVulkanNew(IMPELLER_VERSION, &raw_settings) };

        if raw.is_null() {
            return Err("Failed to create Vulkan context".to_string());
        }

        Ok(Self { raw })
    }

    /// Create a new OpenGL ES context.
    ///
    /// # Safety
    /// The GL context must be current on the calling thread.
    pub unsafe fn new_opengl_es(
        proc_address_callback: sys::ImpellerProcAddressCallback,
        user_data: *mut c_void,
    ) -> Result<Self, String> {
        let raw = sys::ImpellerContextCreateOpenGLESNew(IMPELLER_VERSION, proc_address_callback, user_data);

        if raw.is_null() {
            return Err("Failed to create OpenGL ES context".to_string());
        }

        Ok(Self { raw })
    }

    /// Get internal Vulkan handles managed by this context.
    pub fn get_vulkan_info(&self) -> Option<VulkanInfo> {
        let mut info = ImpellerContextVulkanInfo::default();
        let success = unsafe { sys::ImpellerContextGetVulkanInfo(self.raw, &mut info) };

        if success {
            Some(VulkanInfo {
                vk_instance: info.vk_instance,
                vk_physical_device: info.vk_physical_device,
                vk_logical_device: info.vk_logical_device,
                graphics_queue_family_index: info.graphics_queue_family_index,
                graphics_queue_index: info.graphics_queue_index,
            })
        } else {
            None
        }
    }

    /// Get the raw context handle.
    pub fn raw(&self) -> sys::ImpellerContext {
        self.raw
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerContextRelease(self.raw);
        }
    }
}

impl Clone for Context {
    fn clone(&self) -> Self {
        unsafe {
            sys::ImpellerContextRetain(self.raw);
        }
        Self { raw: self.raw }
    }
}

/// Settings for creating a Vulkan context.
#[derive(Clone)]
pub struct VulkanSettings {
    pub user_data: *mut c_void,
    pub proc_address_callback: sys::ImpellerVulkanProcAddressCallback,
    pub enable_vulkan_validation: bool,
}

impl Default for VulkanSettings {
    fn default() -> Self {
        Self {
            user_data: ptr::null_mut(),
            proc_address_callback: None,
            enable_vulkan_validation: false,
        }
    }
}

unsafe impl Send for VulkanSettings {}

/// Information about the Vulkan handles managed by an Impeller context.
#[derive(Debug, Clone)]
pub struct VulkanInfo {
    pub vk_instance: *mut c_void,
    pub vk_physical_device: *mut c_void,
    pub vk_logical_device: *mut c_void,
    pub graphics_queue_family_index: u32,
    pub graphics_queue_index: u32,
}

unsafe impl Send for VulkanInfo {}
