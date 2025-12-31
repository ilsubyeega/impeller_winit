//! Impeller Surface and Swapchain wrappers

use std::ffi::c_void;

use super::sys::{self, ImpellerISize, ImpellerPixelFormat};
use super::Context;

/// A render target for Impeller.
pub struct Surface {
    raw: sys::ImpellerSurface,
}

unsafe impl Send for Surface {}

impl Surface {
    /// Create a Surface from a raw handle.
    /// 
    /// The handle must be valid and non-null. Ownership is transferred to the Surface.
    pub(crate) fn from_raw(raw: sys::ImpellerSurface) -> Self {
        Self { raw }
    }
    
    /// Create a surface by wrapping an OpenGL framebuffer object.
    ///
    /// The FBO must be complete. Impeller does not take ownership of the FBO.
    pub fn wrap_fbo(
        context: &Context,
        fbo: u64,
        format: ImpellerPixelFormat,
        size: (i64, i64),
    ) -> Result<Self, String> {
        let size = ImpellerISize {
            width: size.0,
            height: size.1,
        };

        let raw = unsafe { sys::ImpellerSurfaceCreateWrappedFBONew(context.raw(), fbo, format, &size) };

        if raw.is_null() {
            return Err("Failed to create surface from FBO".to_string());
        }

        Ok(Self { raw })
    }

    /// Draw a display list onto this surface.
    pub fn draw(&self, display_list: &super::DisplayList) -> bool {
        unsafe { sys::ImpellerSurfaceDrawDisplayList(self.raw, display_list.raw()) }
    }

    /// Present the surface to the underlying window system.
    pub fn present(&self) -> bool {
        unsafe { sys::ImpellerSurfacePresent(self.raw) }
    }

    /// Get the raw surface handle.
    pub fn raw(&self) -> sys::ImpellerSurface {
        self.raw
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerSurfaceRelease(self.raw);
        }
    }
}

impl Clone for Surface {
    fn clone(&self) -> Self {
        unsafe {
            sys::ImpellerSurfaceRetain(self.raw);
        }
        Self { raw: self.raw }
    }
}

/// A Vulkan swapchain for window system integration.
pub struct VulkanSwapchain {
    raw: sys::ImpellerVulkanSwapchain,
}

unsafe impl Send for VulkanSwapchain {}

impl VulkanSwapchain {
    /// Create a new swapchain from a VkSurfaceKHR.
    ///
    /// Ownership of the VkSurfaceKHR is transferred to Impeller.
    ///
    /// # Safety
    ///
    /// - `vulkan_surface_khr` must be a valid `VkSurfaceKHR` handle.
    /// - The caller must ensure the VkSurfaceKHR outlives any operations until
    ///   ownership is transferred to Impeller.
    pub unsafe fn new(context: &Context, vulkan_surface_khr: *mut c_void) -> Result<Self, String> {
        let raw = sys::ImpellerVulkanSwapchainCreateNew(context.raw(), vulkan_surface_khr);

        if raw.is_null() {
            return Err("Failed to create Vulkan swapchain".to_string());
        }

        Ok(Self { raw })
    }

    /// Acquire the next surface to render to.
    ///
    /// This may block until a surface is available.
    pub fn acquire_next_surface(&self) -> Result<Surface, String> {
        let raw = unsafe { sys::ImpellerVulkanSwapchainAcquireNextSurfaceNew(self.raw) };

        if raw.is_null() {
            return Err("Failed to acquire next surface".to_string());
        }

        Ok(Surface { raw })
    }

    /// Update the surface size for the swapchain.
    /// 
    /// This is required on platforms like Wayland where Vulkan cannot
    /// automatically determine the correct surface size. Call this whenever
    /// the window is resized.
    pub fn update_surface_size(&self, width: i64, height: i64) {
        let size = sys::ImpellerISize { width, height };
        unsafe { sys::ImpellerVulkanSwapchainUpdateSurfaceSize(self.raw, &size) };
    }

    /// Get the raw swapchain handle.
    pub fn raw(&self) -> sys::ImpellerVulkanSwapchain {
        self.raw
    }
}

impl Drop for VulkanSwapchain {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerVulkanSwapchainRelease(self.raw);
        }
    }
}

impl Clone for VulkanSwapchain {
    fn clone(&self) -> Self {
        unsafe {
            sys::ImpellerVulkanSwapchainRetain(self.raw);
        }
        Self { raw: self.raw }
    }
}
