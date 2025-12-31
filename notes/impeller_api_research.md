# Impeller API Research Notes

## Overview

Impeller is Flutter's high-performance 2D graphics rendering engine. It provides a standalone C API (`libimpeller.so`) that can be used outside of Flutter.

## Key Components

### Context Creation
- `ImpellerContextCreateVulkanNew(version, settings)` - Creates a Vulkan context
- `ImpellerContextCreateOpenGLESNew(version, proc_address_callback, user_data)` - Creates OpenGL ES context
- `ImpellerContextCreateMetalNew(version)` - Creates Metal context (macOS only)

### Vulkan-specific Types
```c
typedef struct ImpellerContextVulkanSettings {
  void* user_data;
  ImpellerVulkanProcAddressCallback proc_address_callback;
  bool enable_vulkan_validation;
} ImpellerContextVulkanSettings;
```

### Swapchain (Vulkan WSI)
- `ImpellerVulkanSwapchainCreateNew(context, vulkan_surface_khr)` - Create swapchain from VkSurfaceKHR
- `ImpellerVulkanSwapchainAcquireNextSurfaceNew(swapchain)` - Acquire next surface to render to

### Surface (Render Target)
- `ImpellerSurfaceCreateWrappedFBONew(context, fbo, format, size)` - Wrap OpenGL FBO
- `ImpellerSurfaceCreateWrappedMetalDrawableNew(context, drawable)` - Wrap Metal drawable
- `ImpellerSurfaceDrawDisplayList(surface, display_list)` - Draw display list to surface
- `ImpellerSurfacePresent(surface)` - Present surface

### Display Lists (Recorded Drawing Commands)
- `ImpellerDisplayListBuilderNew(cull_rect)` - Create builder
- `ImpellerDisplayListBuilderCreateDisplayListNew(builder)` - Build display list
- Display lists are immutable, reusable, thread-safe, and context-agnostic

### Drawing Operations
- `ImpellerDisplayListBuilderDrawPaint(builder, paint)` - Fill with paint
- `ImpellerDisplayListBuilderDrawRect(builder, rect, paint)` - Draw rectangle
- `ImpellerDisplayListBuilderDrawOval(builder, oval_bounds, paint)` - Draw oval
- `ImpellerDisplayListBuilderDrawPath(builder, path, paint)` - Draw path
- `ImpellerDisplayListBuilderDrawLine(builder, from, to, paint)` - Draw line
- `ImpellerDisplayListBuilderDrawRoundedRect(builder, rect, radii, paint)` - Draw rounded rect

### Transform Stack
- `ImpellerDisplayListBuilderSave(builder)` / `ImpellerDisplayListBuilderRestore(builder)`
- `ImpellerDisplayListBuilderTranslate(builder, x, y)`
- `ImpellerDisplayListBuilderScale(builder, x_scale, y_scale)`
- `ImpellerDisplayListBuilderRotate(builder, angle_degrees)`
- `ImpellerDisplayListBuilderTransform(builder, matrix)`

### Paint
- `ImpellerPaintNew()` - Create paint
- `ImpellerPaintSetColor(paint, color)` - Set color
- `ImpellerPaintSetBlendMode(paint, mode)` - Set blend mode
- `ImpellerPaintSetDrawStyle(paint, style)` - Fill, Stroke, or StrokeAndFill
- `ImpellerPaintSetStrokeWidth(paint, width)` - For stroked shapes
- `ImpellerPaintSetColorSource(paint, source)` - Gradients, textures
- `ImpellerPaintSetMaskFilter(paint, filter)` - For blurs

### Color Types
```c
typedef struct ImpellerColor {
  float red;
  float green;
  float blue;
  float alpha;
  ImpellerColorSpace color_space;
} ImpellerColor;
```

### Path Building
- `ImpellerPathBuilderNew()` - Create builder
- `ImpellerPathBuilderMoveTo(builder, location)`
- `ImpellerPathBuilderLineTo(builder, location)`
- `ImpellerPathBuilderCubicCurveTo(builder, cp1, cp2, end)`
- `ImpellerPathBuilderAddRect(builder, rect)`
- `ImpellerPathBuilderAddOval(builder, bounds)`
- `ImpellerPathBuilderClose(builder)`
- `ImpellerPathBuilderTakePathNew(builder, fill_type)` - Consume and get path

### Gradients
- `ImpellerColorSourceCreateLinearGradientNew(start, end, count, colors, stops, tile_mode, transform)`
- `ImpellerColorSourceCreateRadialGradientNew(center, radius, count, colors, stops, tile_mode, transform)`
- `ImpellerColorSourceCreateSweepGradientNew(center, start, end, count, colors, stops, tile_mode, transform)`

### Reference Counting
- All objects use reference counting
- `*Retain()` - Increment reference count
- `*Release()` - Decrement reference count
- `*New()` functions return objects with ref count of 1

## Version Handling
```c
#define IMPELLER_VERSION IMPELLER_MAKE_VERSION(1, 1, 4, 0)
```
Must pass `IMPELLER_VERSION` to context creation - version mismatch causes failure.

## Thread Safety
- Most objects are thread-safe
- OpenGL context has thread restrictions (must use on calling thread)
- Vulkan/Metal contexts can be used from any thread

## For Wayland Integration (Vulkan)

1. Initialize Vulkan via Impeller's context
2. Get VkInstance, VkPhysicalDevice from `ImpellerContextGetVulkanInfo()`
3. Create VkSurfaceKHR using Wayland-Vulkan extension (VK_KHR_wayland_surface)
4. Create swapchain with `ImpellerVulkanSwapchainCreateNew()`
5. Render loop:
   - Acquire surface from swapchain
   - Build display list with drawing commands
   - Draw display list to surface
   - Present surface

## File Locations
- Header: `impeller/toolkit/interop/impeller.h`
- C++ Wrapper: `impeller/toolkit/interop/impeller.hpp`
- Vulkan Example: `impeller/toolkit/interop/example_vk.c`
- OpenGL Example: `impeller/toolkit/interop/example_gl.c`
- Library: `out/host_debug/libimpeller.so`
