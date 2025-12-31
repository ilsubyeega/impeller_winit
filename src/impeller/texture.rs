//! Texture support for offscreen rendering and readback

use super::context::Context;
use super::surface::Surface;
use super::sys;

/// A render target texture for offscreen rendering.
/// 
/// This texture can be used to render a display list offscreen and then
/// download the pixel data for saving to files or further processing.
pub struct RenderTargetTexture {
    handle: sys::ImpellerTexture,
    width: u32,
    height: u32,
}

impl RenderTargetTexture {
    /// Create a new render target texture with the given dimensions.
    pub fn new(context: &Context, width: u32, height: u32) -> Option<Self> {
        let size = sys::ImpellerISize {
            width: width as i64,
            height: height as i64,
        };
        
        let handle = unsafe {
            sys::ImpellerTextureCreateRenderTargetNew(context.raw(), &size)
        };
        
        if handle.is_null() {
            None
        } else {
            Some(Self { handle, width, height })
        }
    }
    
    /// Get the width of the texture in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }
    
    /// Get the height of the texture in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }
    
    /// Get the raw handle to the texture.
    pub(crate) fn handle(&self) -> sys::ImpellerTexture {
        self.handle
    }
    
    /// Create a surface backed by this texture for rendering.
    /// 
    /// After drawing to the returned surface, you can download the texture
    /// contents using `download_rgba`.
    pub fn create_surface(&self, context: &Context) -> Option<Surface> {
        let surface_handle = unsafe {
            sys::ImpellerSurfaceCreateRenderTargetTextureNew(
                context.raw(),
                self.handle,
            )
        };
        
        if surface_handle.is_null() {
            None
        } else {
            Some(Surface::from_raw(surface_handle))
        }
    }
    
    /// Download the texture contents as RGBA pixels.
    /// 
    /// Returns a Vec<u8> containing the pixel data in RGBA format,
    /// with width * height * 4 bytes total.
    pub fn download_rgba(&self, context: &Context) -> Option<Vec<u8>> {
        let buffer_size = (self.width * self.height * 4) as usize;
        let mut buffer = vec![0u8; buffer_size];
        
        let success = unsafe {
            sys::ImpellerTextureDownloadContents(
                context.raw(),
                self.handle,
                buffer.as_mut_ptr(),
                buffer_size as u64,
            )
        };
        
        if success {
            Some(buffer)
        } else {
            None
        }
    }
}

impl Drop for RenderTargetTexture {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerTextureRelease(self.handle);
        }
    }
}

// Ensure the texture can be safely sent between threads
// (Impeller manages its own thread safety)
unsafe impl Send for RenderTargetTexture {}
