# Project Summary: Impeller + Winit Hello World

## What Was Built

A Rust application demonstrating Flutter's Impeller renderer with winit on Linux Wayland:

- **Window Management**: winit for cross-platform windowing
- **Rendering**: Impeller's Vulkan backend
- **Platform**: Linux Wayland (native, no XWayland)

## Key Features

### Animated Scene
- Gradient background
- 8 rotating colored circles with blur effects
- Center pulsing circle with radial gradient
- Rotating star shape
- Bouncing rectangles
- Animated sine wave
- Runs at 60 FPS

### Impeller Integration
- Safe Rust wrappers for Impeller C API
- Display list building with transforms
- Paint with colors, gradients, blur
- Path building for custom shapes
- Vulkan swapchain management

## Critical Fix: Wayland Swapchain Resize

### The Problem
On Wayland, Impeller's swapchain started at 1x1 pixels and couldn't auto-resize because Wayland returns "undefined" for Vulkan surface extents.

### The Solution
Patched Impeller to expose `ImpellerVulkanSwapchainUpdateSurfaceSize()` API and call it on window resize events.

See: [notes/wayland_swapchain_fix.md](notes/wayland_swapchain_fix.md)

## Limitations

### Framebuffer Capture
Direct pixel readback from swapchain is not possible because:
- Swapchain images are marked as `clipped = true`
- No `VK_IMAGE_USAGE_TRANSFER_SRC` flag

See: [notes/framebuffer_capture_limitation.md](notes/framebuffer_capture_limitation.md)

## Project Structure

```
impeller_winit/
├── src/
│   ├── main.rs           # Application entry, window loop, animated scene
│   ├── impeller/
│   │   ├── mod.rs        # Module exports
│   │   ├── sys.rs        # Raw FFI bindings
│   │   ├── context.rs    # Context wrapper
│   │   ├── surface.rs    # Surface & Swapchain wrappers
│   │   ├── display_list.rs # DisplayList & Builder
│   │   ├── paint.rs      # Paint wrapper
│   │   ├── path.rs       # Path & PathBuilder
│   │   └── ...
│   └── integration.rs    # Wayland + Vulkan surface creation
├── tests/
│   ├── framebuffer_tests.rs
│   └── rendering_tests.rs
├── notes/
│   ├── wayland_swapchain_fix.md
│   └── framebuffer_capture_limitation.md
└── Cargo.toml
```

## Running

```bash
# Build
cargo build

# Run
RUST_LOG=info cargo run

# Test (23 tests)
cargo test
```

## Dependencies

- `winit` - Window creation
- `raw-window-handle` - Platform handles
- `env_logger` / `log` - Logging
- `libc` - dlopen for Vulkan loader
- `libimpeller.so` - Pre-built Impeller library

## Technical Notes

### Vulkan Surface Creation
1. Get VkInstance from Impeller context
2. Get Wayland display/surface from winit
3. Create VkSurfaceKHR via `vkCreateWaylandSurfaceKHR`
4. Create Impeller swapchain with the surface

### Display List Building
1. Create `DisplayListBuilder::new()`
2. Draw shapes with `draw_paint()`, `draw_rect()`, `draw_circle()`, etc.
3. Use transforms with `save()`, `translate()`, `rotate()`, `restore()`
4. Build with `builder.build()` to get `DisplayList`
5. Draw to surface with `surface.draw(&display_list)`
6. Present with `surface.present()`

## Test Results

```
test result: ok. 23 passed; 0 failed; 2 ignored
```

The 2 ignored tests require a graphics context (Vulkan/window) which isn't available in headless CI.
