# Integration Strategy: Winit + Impeller on Wayland

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                        Application                          │
├─────────────────────────────────────────────────────────────┤
│                     Winit (Event Loop)                      │
│  - Window management                                        │
│  - Event handling                                           │
│  - Raw window/display handles                               │
├─────────────────────────────────────────────────────────────┤
│                 Vulkan WSI (VK_KHR_wayland_surface)         │
│  - VkSurfaceKHR from wl_surface                             │
├─────────────────────────────────────────────────────────────┤
│                    Impeller (libimpeller.so)                │
│  - Context (Vulkan backend)                                 │
│  - Swapchain (wraps VkSurfaceKHR)                          │
│  - Display Lists (recorded commands)                        │
│  - Rendering                                                │
├─────────────────────────────────────────────────────────────┤
│                        Wayland                              │
└─────────────────────────────────────────────────────────────┘
```

## Initialization Steps

### 1. Create Winit Event Loop and Window
```rust
let event_loop = EventLoop::new()?;
let window = event_loop.create_window(WindowAttributes::default())?;
```

### 2. Create Impeller Vulkan Context
```rust
// Get Vulkan proc address (via ash or raw)
extern "C" fn proc_address_callback(instance: *mut c_void, name: *const c_char, user_data: *mut c_void) -> *mut c_void {
    // Use ash Entry to resolve
}

let settings = ImpellerContextVulkanSettings {
    user_data: ptr::null_mut(),
    proc_address_callback,
    enable_vulkan_validation: false,
};
let context = ImpellerContextCreateVulkanNew(IMPELLER_VERSION, &settings);
```

### 3. Get Vulkan Handles from Impeller Context
```rust
let mut info = ImpellerContextVulkanInfo::default();
ImpellerContextGetVulkanInfo(context, &mut info);
// info contains: vk_instance, vk_physical_device, vk_logical_device, queue info
```

### 4. Create VkSurfaceKHR from Wayland Handles
```rust
use raw_window_handle::{HasWindowHandle, HasDisplayHandle, RawWindowHandle, RawDisplayHandle};

let window_handle = window.window_handle()?.as_raw();
let display_handle = window.display_handle()?.as_raw();

// Extract Wayland pointers
let (wl_display, wl_surface) = match (display_handle, window_handle) {
    (RawDisplayHandle::Wayland(d), RawWindowHandle::Wayland(w)) => {
        (d.display.as_ptr(), w.surface.as_ptr())
    }
    _ => panic!("Expected Wayland handles"),
};

// Create VkSurfaceKHR
let surface = vkCreateWaylandSurfaceKHR(info.vk_instance, wl_display, wl_surface);
```

### 5. Create Impeller Swapchain
```rust
let swapchain = ImpellerVulkanSwapchainCreateNew(context, surface);
```

### 6. Render Loop
```rust
loop {
    // Handle events from winit
    event_loop.pump_events(...);
    
    // Acquire surface from swapchain
    let surface = ImpellerVulkanSwapchainAcquireNextSurfaceNew(swapchain);
    
    // Build display list
    let builder = ImpellerDisplayListBuilderNew(null);
    // ... add drawing commands ...
    let display_list = ImpellerDisplayListBuilderCreateDisplayListNew(builder);
    
    // Draw and present
    ImpellerSurfaceDrawDisplayList(surface, display_list);
    ImpellerSurfacePresent(surface);
    
    // Cleanup
    ImpellerSurfaceRelease(surface);
    ImpellerDisplayListRelease(display_list);
}
```

## Rust FFI Bindings Structure

```
src/
├── lib.rs
├── impeller/
│   ├── mod.rs
│   ├── sys.rs         # Raw FFI bindings
│   ├── context.rs     # Safe Context wrapper
│   ├── surface.rs     # Safe Surface wrapper
│   ├── swapchain.rs   # Safe Swapchain wrapper
│   ├── display_list.rs # Safe DisplayList/Builder wrappers
│   ├── paint.rs       # Safe Paint wrapper
│   ├── path.rs        # Safe Path/PathBuilder wrappers
│   └── types.rs       # Struct definitions
├── integration/
│   ├── mod.rs
│   └── winit.rs       # Winit-Impeller integration
└── main.rs
```

## Unit Testing with Framebuffer Capture

For headless testing, we can:
1. Create an offscreen surface (render to texture)
2. Or use swiftshader for software Vulkan
3. Read back pixel data and save to PNG

```rust
#[cfg(test)]
mod tests {
    use image::{ImageBuffer, Rgba};
    
    #[test]
    fn test_render_to_png() {
        // Setup offscreen context
        // Render frame
        // Read pixels
        // Save to PNG using image crate
    }
}
```

## Animation

Use time-based animation:
```rust
let start_time = Instant::now();
loop {
    let elapsed = start_time.elapsed().as_secs_f32();
    
    // Animate based on elapsed time
    let rotation = elapsed * 45.0; // 45 degrees per second
    let translation_x = (elapsed * 2.0).sin() * 100.0;
    
    // Build display list with animated transforms
    builder.translate(400.0 + translation_x, 300.0);
    builder.rotate(rotation);
    // ... draw shapes ...
}
```

## Key Challenges

1. **Vulkan WSI Setup** - Need to create VkSurfaceKHR from Wayland handles using Impeller's internal Vulkan instance
2. **Headless Testing** - Need to capture framebuffer without window system
3. **FFI Safety** - Proper lifetime management for Impeller objects
4. **Error Handling** - Impeller returns NULL on errors, need to handle gracefully
