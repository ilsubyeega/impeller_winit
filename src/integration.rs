//! Integration between winit and Impeller for Wayland

use std::ffi::{c_char, c_void};
use std::ptr::NonNull;

use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};

use crate::impeller::{Context, VulkanSettings, VulkanSwapchain};

/// Vulkan proc address resolver using libvulkan
#[cfg(target_os = "linux")]
mod vulkan_loader {
    use std::ffi::{c_char, c_void};
    use std::sync::OnceLock;

    // Wrapper to make *mut c_void Send+Sync
    struct SendSyncPtr(*mut c_void);
    unsafe impl Send for SendSyncPtr {}
    unsafe impl Sync for SendSyncPtr {}

    // libvulkan.so dynamic loading
    type VkGetInstanceProcAddrFn =
        unsafe extern "C" fn(instance: *mut c_void, name: *const c_char) -> *mut c_void;

    // Wrapper for function pointer
    struct ProcAddrFn(VkGetInstanceProcAddrFn);
    unsafe impl Send for ProcAddrFn {}
    unsafe impl Sync for ProcAddrFn {}

    static VULKAN_LIB: OnceLock<Option<SendSyncPtr>> = OnceLock::new();
    static VK_GET_INSTANCE_PROC_ADDR: OnceLock<Option<ProcAddrFn>> = OnceLock::new();

    fn get_vulkan_lib() -> Option<*mut c_void> {
        VULKAN_LIB
            .get_or_init(|| {
                let lib_names = ["libvulkan.so.1", "libvulkan.so"];
                for name in &lib_names {
                    let c_name = std::ffi::CString::new(*name).ok()?;
                    let lib =
                        unsafe { libc::dlopen(c_name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
                    if !lib.is_null() {
                        return Some(SendSyncPtr(lib));
                    }
                }
                None
            })
            .as_ref()
            .map(|p| p.0)
    }

    fn get_vk_get_instance_proc_addr() -> Option<VkGetInstanceProcAddrFn> {
        VK_GET_INSTANCE_PROC_ADDR
            .get_or_init(|| {
                let lib = get_vulkan_lib()?;
                let name = b"vkGetInstanceProcAddr\0";
                let fn_ptr = unsafe { libc::dlsym(lib, name.as_ptr() as *const c_char) };
                if fn_ptr.is_null() {
                    None
                } else {
                    Some(ProcAddrFn(unsafe {
                        std::mem::transmute::<*mut c_void, VkGetInstanceProcAddrFn>(fn_ptr)
                    }))
                }
            })
            .as_ref()
            .map(|p| p.0)
    }

    /// Resolve a Vulkan function pointer by name.
    ///
    /// # Safety
    ///
    /// - `instance` must be a valid `VkInstance` handle or null for global functions.
    /// - `name` must be a valid null-terminated C string containing the function name.
    pub unsafe extern "C" fn vulkan_proc_address(
        instance: *mut c_void,
        name: *const c_char,
        _user_data: *mut c_void,
    ) -> *mut c_void {
        if let Some(vk_get_proc_addr) = get_vk_get_instance_proc_addr() {
            vk_get_proc_addr(instance, name)
        } else {
            std::ptr::null_mut()
        }
    }
}

#[cfg(target_os = "linux")]
pub use vulkan_loader::vulkan_proc_address;

/// Create VkSurfaceKHR from Wayland handles using Vulkan API directly
#[cfg(target_os = "linux")]
pub mod wayland_surface {
    use std::ffi::{c_char, c_void};
    use std::ptr;

    // Vulkan types
    type VkInstance = *mut c_void;
    type VkSurfaceKHR = u64;
    type VkResult = i32;
    type VkFlags = u32;
    type VkStructureType = i32;

    const VK_SUCCESS: VkResult = 0;
    const VK_STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR: VkStructureType = 1000006000;

    #[allow(non_camel_case_types)]
    type PFN_vkGetInstanceProcAddr =
        unsafe extern "C" fn(instance: VkInstance, name: *const c_char) -> *mut c_void;

    #[repr(C)]
    struct VkWaylandSurfaceCreateInfoKHR {
        s_type: VkStructureType,
        p_next: *const c_void,
        flags: VkFlags,
        display: *mut c_void,
        surface: *mut c_void,
    }

    #[allow(non_camel_case_types)]
    type PFN_vkCreateWaylandSurfaceKHR = unsafe extern "C" fn(
        instance: VkInstance,
        create_info: *const VkWaylandSurfaceCreateInfoKHR,
        allocator: *const c_void,
        surface: *mut VkSurfaceKHR,
    ) -> VkResult;

    /// Create a Vulkan surface from Wayland display and surface handles.
    ///
    /// # Safety
    ///
    /// - `vk_instance` must be a valid `VkInstance` handle.
    /// - `wl_display` must be a valid `wl_display` pointer.
    /// - `wl_surface` must be a valid `wl_surface` pointer.
    /// - `vk_get_instance_proc_addr` must be a valid function pointer.
    pub unsafe fn create_wayland_surface(
        vk_instance: *mut c_void,
        wl_display: *mut c_void,
        wl_surface: *mut c_void,
        vk_get_instance_proc_addr: PFN_vkGetInstanceProcAddr,
    ) -> Result<*mut c_void, String> {
        // Get vkCreateWaylandSurfaceKHR
        let fn_name = b"vkCreateWaylandSurfaceKHR\0";
        let create_fn = vk_get_instance_proc_addr(vk_instance, fn_name.as_ptr() as *const c_char);
        if create_fn.is_null() {
            return Err("vkCreateWaylandSurfaceKHR not found".to_string());
        }

        let create_wayland_surface: PFN_vkCreateWaylandSurfaceKHR = std::mem::transmute(create_fn);

        let create_info = VkWaylandSurfaceCreateInfoKHR {
            s_type: VK_STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR,
            p_next: ptr::null(),
            flags: 0,
            display: wl_display,
            surface: wl_surface,
        };

        let mut surface: VkSurfaceKHR = 0;
        let result = create_wayland_surface(vk_instance, &create_info, ptr::null(), &mut surface);

        if result != VK_SUCCESS {
            return Err(format!("vkCreateWaylandSurfaceKHR failed: {}", result));
        }

        // VkSurfaceKHR is a 64-bit handle, we treat it as a pointer for Impeller
        Ok(surface as *mut c_void)
    }
}

/// Extract Wayland handles from a window
pub fn get_wayland_handles<W: HasWindowHandle + HasDisplayHandle + ?Sized>(
    window: &W,
) -> Result<(NonNull<c_void>, NonNull<c_void>), String> {
    let window_handle = window
        .window_handle()
        .map_err(|e| format!("Failed to get window handle: {:?}", e))?;
    let display_handle = window
        .display_handle()
        .map_err(|e| format!("Failed to get display handle: {:?}", e))?;

    match (display_handle.as_raw(), window_handle.as_raw()) {
        (RawDisplayHandle::Wayland(d), RawWindowHandle::Wayland(w)) => {
            // In raw-window-handle 0.6, these are NonNull directly
            let display = d.display;
            let surface = w.surface;
            Ok((display.cast(), surface.cast()))
        }
        _ => Err("Not a Wayland window".to_string()),
    }
}

/// Create an Impeller Vulkan context and swapchain for a winit window
#[cfg(target_os = "linux")]
pub fn create_impeller_swapchain<W: HasWindowHandle + HasDisplayHandle + ?Sized>(
    window: &W,
) -> Result<(Context, VulkanSwapchain), String> {
    // Create Impeller context with Vulkan
    let settings = VulkanSettings {
        user_data: std::ptr::null_mut(),
        proc_address_callback: Some(vulkan_proc_address),
        enable_vulkan_validation: false,
    };

    let context = Context::new_vulkan(&settings)?;

    // Get Vulkan info from context
    let vulkan_info = context
        .get_vulkan_info()
        .ok_or("Failed to get Vulkan info from context")?;

    // Get Wayland handles
    let (wl_display, wl_surface) = get_wayland_handles(window)?;

    // Create VkSurfaceKHR
    let vk_get_instance_proc_addr: unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
    ) -> *mut c_void = unsafe { std::mem::transmute(vulkan_proc_address as *const ()) };

    let vk_surface = unsafe {
        wayland_surface::create_wayland_surface(
            vulkan_info.vk_instance,
            wl_display.as_ptr(),
            wl_surface.as_ptr(),
            vk_get_instance_proc_addr,
        )?
    };

    // Create Impeller swapchain
    // SAFETY: vk_surface is a valid VkSurfaceKHR handle created above
    let swapchain = unsafe { VulkanSwapchain::new(&context, vk_surface)? };

    Ok((context, swapchain))
}
