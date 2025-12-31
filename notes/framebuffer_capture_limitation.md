# Framebuffer Capture Limitation

## The Challenge

The goal was to implement framebuffer capture to PNG for testing and debugging. However, direct pixel readback from Impeller's swapchain is **not possible** due to Vulkan configuration.

## Technical Details

### Why Swapchain Images Can't Be Read Back

In Impeller's `KHRSwapchainImplVK::KHRSwapchainImplVK()`:

```cpp
swapchain_info.clipped = true;
```

The `clipped = true` setting tells Vulkan that we promise **never to read the swapchain images**. This is similar to `[CAMetalLayer framebufferOnly]` in Metal. The comment in the code says:

> "If we set the clipped value to true, Vulkan expects we will never read back from the buffer."

This allows the Vulkan driver to optimize the swapchain images for presentation only, potentially using formats or memory layouts that are faster for display but impossible to read.

### Additionally

The swapchain images have:
```cpp
swapchain_info.imageUsage = vk::ImageUsageFlagBits::eColorAttachment |
                            vk::ImageUsageFlagBits::eInputAttachment;
```

Note the absence of `vk::ImageUsageFlagBits::eTransferSrc`, which would be needed to copy from the image to a readable buffer.

## Potential Solutions

### 1. Offscreen Rendering (Not Exposed in C API)

Impeller has internal support for rendering to textures:
- `impeller::Texture` - Can hold pixel data
- `DeviceBuffer` - Can be used to copy texture data
- `BlitPass::CopyTextureToBuffer()` - Copies texture to readable buffer

However, these are not exposed in the public C API (`impeller.h`).

### 2. OpenGL Backend with FBO

The OpenGL backend allows wrapping FBOs:
```c
ImpellerSurface surface = ImpellerSurfaceCreateWrappedFBONew(
    context, fbo, format, &size);
```

OpenGL FBOs can be read back with `glReadPixels()`. This approach would require:
1. Creating an OpenGL context instead of Vulkan
2. Creating a readable FBO
3. Rendering to the FBO
4. Reading with `glReadPixels()`

### 3. Use Impeller's Internal Golden Test Framework

Impeller has a golden test framework in:
- `impeller/golden_tests/screenshot.h`
- `impeller/golden_tests/vulkan_screenshotter.h`

This framework can capture rendered content to PNG, but it's internal to the testing infrastructure and not exposed for general use.

### 4. Add Custom C API for Texture Readback (Future Work)

This would require:
1. Creating a texture with `ImpellerTextureCreateWithContentsNew()`
2. Adding a new API to render a DisplayList to a texture
3. Adding a new API to download texture pixels to CPU memory

Example of what the API might look like:
```c
// Proposed new API
ImpellerTexture ImpellerTextureCreateRenderTarget(context, descriptor);
bool ImpellerSurfaceRenderToTexture(surface, display_list, texture);
bool ImpellerTextureDownloadPixels(texture, buffer, size);
```

## Current Workaround

For now, testing is done through:
1. **API Tests**: Verify that all drawing calls succeed without errors
2. **Visual Inspection**: Run the app manually and observe the window
3. **Validation Layers**: Enable Vulkan validation to catch errors

The unit tests in `tests/rendering_tests.rs` verify that:
- Display lists can be built successfully
- All drawing operations complete without panic
- Various shapes, gradients, and transforms work correctly

## Recommendation

If pixel-perfect testing is required, consider:
1. Patching Impeller to add texture readback APIs
2. Using the OpenGL backend with readable FBOs
3. Contributing a proper solution to the Flutter/Impeller project
