# Impeller Wayland Swapchain Fix

## Problem

The original issue was that **the window only rendered a solid background** with no visible shapes. This was caused by a known Impeller limitation on Wayland platforms (Issue #163070).

### Root Cause

1. Impeller's `KHRSwapchainVK` creates the swapchain at an initial size of **1x1 pixels**
2. On most platforms, Impeller auto-detects the correct size via `vkGetPhysicalDeviceSurfaceCapabilitiesKHR`
3. On **Wayland**, the Vulkan surface capabilities return `0xFFFFFFFF` for `currentExtent`, meaning "size undefined"
4. When `GetCurrentUnderlyingSurfaceSize()` returns `nullopt`, the swapchain keeps its 1x1 size
5. All rendering happens at 1x1, which is then scaled/clipped incorrectly

### The Code Path

```cpp
// khr_swapchain_vk.cc
size_ = impl_->GetCurrentUnderlyingSurfaceSize().value_or(size_);  // Falls back to 1x1!

// khr_swapchain_impl_vk.cc
if (surface_caps.currentExtent.width == kCurrentExtentsPlaceholder ||
    surface_caps.currentExtent.height == kCurrentExtentsPlaceholder) {
  return std::nullopt;  // Wayland returns 0xFFFFFFFF!
}
```

## Solution

We patched Impeller to expose the `UpdateSurfaceSize()` method in the C API:

### 1. Added C API Function (`impeller.h`)

```cpp
IMPELLER_EXPORT
void ImpellerVulkanSwapchainUpdateSurfaceSize(
    ImpellerVulkanSwapchain IMPELLER_NONNULL swapchain,
    const ImpellerISize* IMPELLER_NONNULL size);
```

### 2. Added Implementation (`impeller.cc`)

```cpp
IMPELLER_EXTERN_C
void ImpellerVulkanSwapchainUpdateSurfaceSize(ImpellerVulkanSwapchain swapchain,
                                              const ImpellerISize* size) {
  if (size == nullptr) {
    return;
  }
  GetPeer(swapchain)->UpdateSurfaceSize(ISize::MakeWH(size->width, size->height));
}
```

### 3. Added Method to Interop Wrapper (`swapchain_vk.h/.cc`)

```cpp
void UpdateSurfaceSize(const ISize& size);
```

### 4. Added Rust Bindings

```rust
// sys.rs
pub fn ImpellerVulkanSwapchainUpdateSurfaceSize(
    swapchain: ImpellerVulkanSwapchain,
    size: *const ImpellerISize,
);

// surface.rs
pub fn update_surface_size(&self, width: i64, height: i64) {
    let size = sys::ImpellerISize { width, height };
    unsafe { sys::ImpellerVulkanSwapchainUpdateSurfaceSize(self.raw, &size) };
}
```

### 5. Call on Window Events

```rust
// main.rs - On window creation:
let size = window.surface_size();
swapchain.update_surface_size(size.width as i64, size.height as i64);

// On resize:
WindowEvent::SurfaceResized(size) => {
    renderer.swapchain.update_surface_size(size.width as i64, size.height as i64);
}
```

## Files Modified

### Impeller Source (C++)
- `third_party/flutter/engine/src/flutter/impeller/toolkit/interop/impeller.h` - Added API declaration
- `third_party/flutter/engine/src/flutter/impeller/toolkit/interop/impeller.cc` - Added implementation
- `third_party/flutter/engine/src/flutter/impeller/toolkit/interop/backend/vulkan/swapchain_vk.h` - Added wrapper method
- `third_party/flutter/engine/src/flutter/impeller/toolkit/interop/backend/vulkan/swapchain_vk.cc` - Added wrapper impl

### Rust Bindings
- `src/impeller/sys.rs` - Added FFI declaration
- `src/impeller/surface.rs` - Added Rust wrapper

### Application
- `src/main.rs` - Call resize on window events

## Rebuilding Impeller

After making the C++ changes:

```bash
export PATH="/home/cachyos/impeller_winit/third_party/depot_tools:$PATH"
cd /home/cachyos/impeller_winit/third_party/flutter/engine/src
ninja -C out/host_debug libimpeller.so
```

## Verification

After the fix:
- App runs at 60 FPS
- `draw()` and `present()` return `true`
- Swapchain size correctly set to window size (e.g., 1908x2120)
- 23 unit tests pass

## Related Issues

- Flutter Issue #163070: "libImpeller: Allow explicit resizing of Vulkan swapchains"
- The TODO comment in the code: `TODO(163070): Expose the API to set surface size in impeller.h`
