//! Impeller Paint wrapper

use super::sys::{self, ImpellerBlendMode, ImpellerColor, ImpellerDrawStyle, ImpellerStrokeCap, ImpellerStrokeJoin};

/// Paint controls the behavior of draw calls.
pub struct Paint {
    raw: sys::ImpellerPaint,
}

impl Paint {
    /// Create a new paint with default values.
    pub fn new() -> Self {
        let raw = unsafe { sys::ImpellerPaintNew() };
        assert!(!raw.is_null(), "Failed to create paint");
        Self { raw }
    }

    /// Set the paint color.
    pub fn set_color(&mut self, color: ImpellerColor) -> &mut Self {
        unsafe { sys::ImpellerPaintSetColor(self.raw, &color) };
        self
    }

    /// Set the paint color from RGBA values.
    pub fn set_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.set_color(ImpellerColor::new(r, g, b, a))
    }

    /// Set the blend mode.
    pub fn set_blend_mode(&mut self, mode: ImpellerBlendMode) -> &mut Self {
        unsafe { sys::ImpellerPaintSetBlendMode(self.raw, mode) };
        self
    }

    /// Set the draw style (fill, stroke, or both).
    pub fn set_draw_style(&mut self, style: ImpellerDrawStyle) -> &mut Self {
        unsafe { sys::ImpellerPaintSetDrawStyle(self.raw, style) };
        self
    }

    /// Set the stroke cap style.
    pub fn set_stroke_cap(&mut self, cap: ImpellerStrokeCap) -> &mut Self {
        unsafe { sys::ImpellerPaintSetStrokeCap(self.raw, cap) };
        self
    }

    /// Set the stroke join style.
    pub fn set_stroke_join(&mut self, join: ImpellerStrokeJoin) -> &mut Self {
        unsafe { sys::ImpellerPaintSetStrokeJoin(self.raw, join) };
        self
    }

    /// Set the stroke width.
    pub fn set_stroke_width(&mut self, width: f32) -> &mut Self {
        unsafe { sys::ImpellerPaintSetStrokeWidth(self.raw, width) };
        self
    }

    /// Set the stroke miter limit.
    pub fn set_stroke_miter(&mut self, miter: f32) -> &mut Self {
        unsafe { sys::ImpellerPaintSetStrokeMiter(self.raw, miter) };
        self
    }

    /// Set a linear gradient color source.
    pub fn set_linear_gradient(
        &mut self,
        start: (f32, f32),
        end: (f32, f32),
        colors: &[ImpellerColor],
        stops: &[f32],
        tile_mode: sys::ImpellerTileMode,
    ) -> &mut Self {
        assert_eq!(colors.len(), stops.len(), "Colors and stops must have same length");

        let start_point = sys::ImpellerPoint { x: start.0, y: start.1 };
        let end_point = sys::ImpellerPoint { x: end.0, y: end.1 };

        let source = unsafe {
            sys::ImpellerColorSourceCreateLinearGradientNew(
                &start_point,
                &end_point,
                colors.len() as u32,
                colors.as_ptr(),
                stops.as_ptr(),
                tile_mode,
                std::ptr::null(),
            )
        };

        if !source.is_null() {
            unsafe {
                sys::ImpellerPaintSetColorSource(self.raw, source);
                sys::ImpellerColorSourceRelease(source);
            }
        }
        self
    }

    /// Set a radial gradient color source.
    pub fn set_radial_gradient(
        &mut self,
        center: (f32, f32),
        radius: f32,
        colors: &[ImpellerColor],
        stops: &[f32],
        tile_mode: sys::ImpellerTileMode,
    ) -> &mut Self {
        assert_eq!(colors.len(), stops.len(), "Colors and stops must have same length");

        let center_point = sys::ImpellerPoint { x: center.0, y: center.1 };

        let source = unsafe {
            sys::ImpellerColorSourceCreateRadialGradientNew(
                &center_point,
                radius,
                colors.len() as u32,
                colors.as_ptr(),
                stops.as_ptr(),
                tile_mode,
                std::ptr::null(),
            )
        };

        if !source.is_null() {
            unsafe {
                sys::ImpellerPaintSetColorSource(self.raw, source);
                sys::ImpellerColorSourceRelease(source);
            }
        }
        self
    }

    /// Set a blur mask filter.
    pub fn set_blur(&mut self, style: sys::ImpellerBlurStyle, sigma: f32) -> &mut Self {
        let filter = unsafe { sys::ImpellerMaskFilterCreateBlurNew(style, sigma) };
        if !filter.is_null() {
            unsafe {
                sys::ImpellerPaintSetMaskFilter(self.raw, filter);
                sys::ImpellerMaskFilterRelease(filter);
            }
        }
        self
    }

    /// Get the raw paint handle.
    pub fn raw(&self) -> sys::ImpellerPaint {
        self.raw
    }
}

impl Default for Paint {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Paint {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerPaintRelease(self.raw);
        }
    }
}

impl Clone for Paint {
    fn clone(&self) -> Self {
        unsafe {
            sys::ImpellerPaintRetain(self.raw);
        }
        Self { raw: self.raw }
    }
}
