# Offscreen Rendering and Framebuffer Capture

This document describes the offscreen rendering and framebuffer capture functionality added to the Impeller C API and Rust bindings.

## Overview

The original Impeller C API allows rendering to swapchain surfaces for on-screen display, but doesn't provide a way to render to textures and read back the pixel data. This is essential for:

1. **Unit testing** - Visual verification of rendering output
2. **Golden test comparisons** - Automated regression testing
3. **Screenshot capture** - Saving rendered frames for debugging
4. **Offscreen rendering** - Rendering to textures for use in other contexts

## Implementation

### C API Additions (impeller.h / impeller.cc)

Three new functions were added:

```c
// Create a render target texture suitable for offscreen rendering
IMPELLER_EXPORT IMPELLER_NODISCARD ImpellerTexture IMPELLER_NULLABLE
ImpellerTextureCreateRenderTargetNew(ImpellerContext context,
                                     const ImpellerISize* size);

// Get the size of a texture
IMPELLER_EXPORT bool ImpellerTextureGetSize(ImpellerTexture texture,
                                            ImpellerISize* size);

// Download texture contents to a buffer
IMPELLER_EXPORT bool ImpellerTextureDownloadContents(
    ImpellerContext context,
    ImpellerTexture texture,
    uint8_t* buffer,
    uint64_t buffer_size);

// Create a surface backed by a render target texture
IMPELLER_EXPORT IMPELLER_NODISCARD ImpellerSurface IMPELLER_NULLABLE
ImpellerSurfaceCreateRenderTargetTextureNew(ImpellerContext context,
                                            ImpellerTexture texture);
```

### Rust API (texture.rs)

A new `RenderTargetTexture` type provides a safe wrapper:

```rust
pub struct RenderTargetTexture {
    // ... internal fields
}

impl RenderTargetTexture {
    /// Create a new render target texture with the given dimensions.
    pub fn new(context: &Context, width: u32, height: u32) -> Option<Self>;
    
    /// Get the width of the texture in pixels.
    pub fn width(&self) -> u32;
    
    /// Get the height of the texture in pixels.
    pub fn height(&self) -> u32;
    
    /// Create a surface backed by this texture for rendering.
    pub fn create_surface(&self, context: &Context) -> Option<Surface>;
    
    /// Download the texture contents as RGBA pixels.
    pub fn download_rgba(&self, context: &Context) -> Option<Vec<u8>>;
}
```

## Usage Example

```rust
use impeller_winit::impeller::{
    Context, DisplayListBuilder, ImpellerColor, Paint, RenderTargetTexture,
};

// Create the context (using the Vulkan proc address callback)
let context = Context::new_vulkan(&settings)?;

// Create a 256x256 render target texture
let texture = RenderTargetTexture::new(&context, 256, 256)
    .expect("Should create texture");

// Create a surface for rendering
let surface = texture.create_surface(&context)
    .expect("Should create surface");

// Build a display list with some content
let mut builder = DisplayListBuilder::new();
let mut paint = Paint::new();
paint.set_color(ImpellerColor::new(1.0, 0.0, 0.0, 1.0)); // Red
builder.draw_paint(&paint);
let display_list = builder.build();

// Draw to the texture
surface.draw(&display_list);

// Download the pixels
let pixels = texture.download_rgba(&context)
    .expect("Should download pixels");

// pixels is now a Vec<u8> with width * height * 4 bytes (RGBA)
assert_eq!(pixels.len(), 256 * 256 * 4);

// Save to PNG using the png crate
save_rgba_to_png(&pixels, 256, 256, "output.png")?;
```

## Implementation Details

### Texture Creation

The render target texture is created with:
- `StorageMode::kDevicePrivate` - GPU-optimal storage
- `PixelFormat::kR8G8B8A8UNormInt` - RGBA 8-bit per channel
- `TextureUsage::kRenderTarget | TextureUsage::kShaderRead` - Can be rendered to and read from

### Surface Creation

The surface wraps a `RenderTarget` with:
- Color attachment using the render target texture
- Depth/stencil attachments created automatically
- `LoadAction::kClear` to start with a clean slate
- `StoreAction::kStore` to preserve the rendered content

### Pixel Download

The download process:
1. Creates a host-visible device buffer with `readback = true`
2. Creates a blit pass to copy texture data to the buffer
3. Submits the command buffer and waits for completion
4. Invalidates the buffer to ensure CPU can read GPU writes
5. Copies the data to the user-provided buffer

## Known Limitations

1. **Vulkan validation warnings** - When rendering to a texture that was previously used as a shader read texture, there are validation warnings about image layout transitions. These don't affect functionality but should be addressed in a future Impeller update.

2. **Synchronous operation** - The download is synchronous and blocks until the GPU completes. For performance-critical applications, an async API would be better.

3. **No MSAA support** - The current implementation doesn't support multi-sample anti-aliasing for offscreen targets.

## Test Files

See `tests/offscreen_capture_tests.rs` for working examples:
- `test_create_render_target_texture` - Basic texture creation
- `test_offscreen_solid_color` - Render and verify solid color
- `test_save_frame_to_png` - Save rendered frame to PNG file
- `test_complex_scene_to_png` - Render complex scene with shapes and paths
- `test_download_cleared_texture` - Verify cleared texture download

Test outputs are saved to `test_output/` directory.
