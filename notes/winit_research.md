# Winit Wayland Research Notes

## Overview

Winit is a cross-platform window creation and event loop library for Rust. It provides native Wayland support through the `winit-wayland` backend.

## Key APIs

### Event Loop
```rust
use winit::event_loop::EventLoop;
let event_loop = EventLoop::new()?;
event_loop.set_control_flow(ControlFlow::Poll); // Or ControlFlow::Wait
event_loop.run_app(app)?;
```

### ApplicationHandler Trait
```rust
trait ApplicationHandler {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop);
    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, id: WindowId, event: WindowEvent);
    // Optional: about_to_wait, suspended, resumed, etc.
}
```

### Window Creation
```rust
let window = event_loop.create_window(WindowAttributes::default())?;
```

### Window Events
- `WindowEvent::CloseRequested` - User wants to close window
- `WindowEvent::RedrawRequested` - Window needs redrawing
- `WindowEvent::Resized(PhysicalSize)` - Window was resized
- `WindowEvent::ScaleFactorChanged` - DPI changed
- `WindowEvent::KeyboardInput`, `WindowEvent::MouseInput`, etc.

## Raw Window Handle (rwh_06)

Winit implements `HasWindowHandle` and `HasDisplayHandle` traits:

```rust
use raw_window_handle::{HasWindowHandle, HasDisplayHandle};

// For Wayland window:
impl HasWindowHandle for Window {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = WaylandWindowHandle::new(wl_surface_ptr);
        Ok(WindowHandle::borrow_raw(raw.into()))
    }
}

impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let raw = WaylandDisplayHandle::new(wl_display_ptr);
        Ok(DisplayHandle::borrow_raw(raw.into()))
    }
}
```

## Wayland-Specific Extensions

```rust
use winit_wayland::{WindowExtWayland, ActiveEventLoopExtWayland};

// Check if running on Wayland
if event_loop.is_wayland() { ... }

// Get xdg_toplevel pointer
if let Some(toplevel) = window.xdg_toplevel() { ... }
```

## Vulkan Integration Pattern

For Vulkan + Wayland, we need:
1. `wl_display` pointer from `DisplayHandle`
2. `wl_surface` pointer from `WindowHandle`
3. Use `vkCreateWaylandSurfaceKHR` to create VkSurfaceKHR

```rust
use ash::vk;
use ash::extensions::khr::WaylandSurface;

let wayland_surface = WaylandSurface::new(&entry, &instance);
let create_info = vk::WaylandSurfaceCreateInfoKHR::builder()
    .display(wl_display_ptr)
    .surface(wl_surface_ptr);
let surface = wayland_surface.create_wayland_surface(&create_info, None)?;
```

## Important Notes

1. **Windows don't appear until drawn** - Must render something before window is visible
2. **Wayland decorations** - Handled by client-side decorations (CSD) by default
3. **No XWayland** - Pure Wayland, no X11 fallback
4. **DPI Awareness** - Use `window.scale_factor()` for proper scaling

## Dependencies for Wayland/Vulkan

```toml
[dependencies]
winit = { version = "0.30", features = ["wayland", "rwh_06"] }
raw-window-handle = "0.6"
ash = { version = "0.38", default-features = false, features = ["linked"] }
```

## Local Winit Path

The workspace has winit at:
- `/home/cachyos/impeller_winit/third_party/winit/`
- Use with `path = "third_party/winit/winit"` in Cargo.toml
