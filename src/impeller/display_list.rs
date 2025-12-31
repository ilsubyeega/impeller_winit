//! Impeller DisplayList and DisplayListBuilder wrappers

use std::ptr;

use super::sys::{
    self, ImpellerClipOperation, ImpellerColor, ImpellerMatrix, ImpellerPoint, ImpellerRect,
    ImpellerRoundingRadii,
};
use super::{Paint, Path};

/// An immutable, reusable display list containing recorded drawing commands.
pub struct DisplayList {
    raw: sys::ImpellerDisplayList,
}

unsafe impl Send for DisplayList {}
unsafe impl Sync for DisplayList {}

impl DisplayList {
    /// Get the raw display list handle.
    pub fn raw(&self) -> sys::ImpellerDisplayList {
        self.raw
    }
}

impl Drop for DisplayList {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerDisplayListRelease(self.raw);
        }
    }
}

impl Clone for DisplayList {
    fn clone(&self) -> Self {
        unsafe {
            sys::ImpellerDisplayListRetain(self.raw);
        }
        Self { raw: self.raw }
    }
}

/// Builder for creating display lists.
pub struct DisplayListBuilder {
    raw: sys::ImpellerDisplayListBuilder,
}

impl DisplayListBuilder {
    /// Create a new display list builder.
    ///
    /// An optional cull rectangle may be specified for optimization.
    pub fn new() -> Self {
        let raw = unsafe { sys::ImpellerDisplayListBuilderNew(ptr::null()) };
        assert!(!raw.is_null(), "Failed to create display list builder");
        Self { raw }
    }

    /// Create a new display list builder with a cull rectangle.
    pub fn with_cull_rect(cull_rect: ImpellerRect) -> Self {
        let raw = unsafe { sys::ImpellerDisplayListBuilderNew(&cull_rect) };
        assert!(!raw.is_null(), "Failed to create display list builder");
        Self { raw }
    }

    /// Build the display list, resetting the builder.
    pub fn build(&mut self) -> DisplayList {
        let raw = unsafe { sys::ImpellerDisplayListBuilderCreateDisplayListNew(self.raw) };
        assert!(!raw.is_null(), "Failed to build display list");
        DisplayList { raw }
    }

    // =========================================================================
    // Transform Stack
    // =========================================================================

    /// Save the current transform and clip state.
    pub fn save(&mut self) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderSave(self.raw) };
        self
    }

    /// Restore the most recently saved transform and clip state.
    pub fn restore(&mut self) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderRestore(self.raw) };
        self
    }

    /// Save, apply transforms, draw, and restore in a closure.
    pub fn with_save<F: FnOnce(&mut Self)>(&mut self, f: F) -> &mut Self {
        self.save();
        f(self);
        self.restore();
        self
    }

    /// Apply a scale transform.
    pub fn scale(&mut self, x: f32, y: f32) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderScale(self.raw, x, y) };
        self
    }

    /// Apply a uniform scale transform.
    pub fn scale_uniform(&mut self, s: f32) -> &mut Self {
        self.scale(s, s)
    }

    /// Apply a rotation transform (in degrees, clockwise).
    pub fn rotate(&mut self, degrees: f32) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderRotate(self.raw, degrees) };
        self
    }

    /// Apply a translation transform.
    pub fn translate(&mut self, x: f32, y: f32) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderTranslate(self.raw, x, y) };
        self
    }

    /// Apply a matrix transform.
    pub fn transform(&mut self, matrix: &ImpellerMatrix) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderTransform(self.raw, matrix) };
        self
    }

    /// Reset the transform to identity.
    pub fn reset_transform(&mut self) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderResetTransform(self.raw) };
        self
    }

    /// Get the current save stack size.
    pub fn save_count(&self) -> u32 {
        unsafe { sys::ImpellerDisplayListBuilderGetSaveCount(self.raw) }
    }

    /// Restore to a specific save count.
    pub fn restore_to_count(&mut self, count: u32) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderRestoreToCount(self.raw, count) };
        self
    }

    // =========================================================================
    // Clipping
    // =========================================================================

    /// Clip to a rectangle.
    pub fn clip_rect(&mut self, rect: ImpellerRect, op: ImpellerClipOperation) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderClipRect(self.raw, &rect, op) };
        self
    }

    /// Clip to an oval.
    pub fn clip_oval(&mut self, bounds: ImpellerRect, op: ImpellerClipOperation) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderClipOval(self.raw, &bounds, op) };
        self
    }

    /// Clip to a rounded rectangle.
    pub fn clip_rounded_rect(
        &mut self,
        rect: ImpellerRect,
        radii: ImpellerRoundingRadii,
        op: ImpellerClipOperation,
    ) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderClipRoundedRect(self.raw, &rect, &radii, op) };
        self
    }

    /// Clip to a path.
    pub fn clip_path(&mut self, path: &Path, op: ImpellerClipOperation) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderClipPath(self.raw, path.raw(), op) };
        self
    }

    // =========================================================================
    // Drawing Commands
    // =========================================================================

    /// Fill the current clip with the paint.
    pub fn draw_paint(&mut self, paint: &Paint) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderDrawPaint(self.raw, paint.raw()) };
        self
    }

    /// Draw a line.
    pub fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, paint: &Paint) -> &mut Self {
        let from = ImpellerPoint { x: x1, y: y1 };
        let to = ImpellerPoint { x: x2, y: y2 };
        unsafe { sys::ImpellerDisplayListBuilderDrawLine(self.raw, &from, &to, paint.raw()) };
        self
    }

    /// Draw a line from points.
    pub fn draw_line_points(&mut self, from: ImpellerPoint, to: ImpellerPoint, paint: &Paint) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderDrawLine(self.raw, &from, &to, paint.raw()) };
        self
    }

    /// Draw a dashed line.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_dashed_line(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        on_length: f32,
        off_length: f32,
        paint: &Paint,
    ) -> &mut Self {
        let from = ImpellerPoint { x: x1, y: y1 };
        let to = ImpellerPoint { x: x2, y: y2 };
        unsafe {
            sys::ImpellerDisplayListBuilderDrawDashedLine(
                self.raw,
                &from,
                &to,
                on_length,
                off_length,
                paint.raw(),
            )
        };
        self
    }

    /// Draw a dashed line from points.
    pub fn draw_dashed_line_points(
        &mut self,
        from: ImpellerPoint,
        to: ImpellerPoint,
        on_length: f32,
        off_length: f32,
        paint: &Paint,
    ) -> &mut Self {
        unsafe {
            sys::ImpellerDisplayListBuilderDrawDashedLine(
                self.raw,
                &from,
                &to,
                on_length,
                off_length,
                paint.raw(),
            )
        };
        self
    }

    /// Draw a rectangle.
    pub fn draw_rect(&mut self, x: f32, y: f32, width: f32, height: f32, paint: &Paint) -> &mut Self {
        let rect = ImpellerRect { x, y, width, height };
        unsafe { sys::ImpellerDisplayListBuilderDrawRect(self.raw, &rect, paint.raw()) };
        self
    }

    /// Draw a rectangle from an ImpellerRect.
    pub fn draw_rect_struct(&mut self, rect: ImpellerRect, paint: &Paint) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderDrawRect(self.raw, &rect, paint.raw()) };
        self
    }

    /// Draw an oval.
    pub fn draw_oval(&mut self, x: f32, y: f32, width: f32, height: f32, paint: &Paint) -> &mut Self {
        let bounds = ImpellerRect { x, y, width, height };
        unsafe { sys::ImpellerDisplayListBuilderDrawOval(self.raw, &bounds, paint.raw()) };
        self
    }

    /// Draw a circle.
    pub fn draw_circle(&mut self, cx: f32, cy: f32, radius: f32, paint: &Paint) -> &mut Self {
        self.draw_oval(cx - radius, cy - radius, radius * 2.0, radius * 2.0, paint)
    }

    /// Draw a rounded rectangle.
    pub fn draw_rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        paint: &Paint,
    ) -> &mut Self {
        let rect = ImpellerRect { x, y, width, height };
        let radii = ImpellerRoundingRadii {
            top_left: ImpellerPoint { x: radius, y: radius },
            top_right: ImpellerPoint { x: radius, y: radius },
            bottom_left: ImpellerPoint { x: radius, y: radius },
            bottom_right: ImpellerPoint { x: radius, y: radius },
        };
        unsafe {
            sys::ImpellerDisplayListBuilderDrawRoundedRect(self.raw, &rect, &radii, paint.raw())
        };
        self
    }

    /// Draw a rounded rectangle with custom radii.
    pub fn draw_rounded_rect_radii(
        &mut self,
        rect: ImpellerRect,
        radii: ImpellerRoundingRadii,
        paint: &Paint,
    ) -> &mut Self {
        unsafe {
            sys::ImpellerDisplayListBuilderDrawRoundedRect(self.raw, &rect, &radii, paint.raw())
        };
        self
    }

    /// Draw a path.
    pub fn draw_path(&mut self, path: &Path, paint: &Paint) -> &mut Self {
        unsafe { sys::ImpellerDisplayListBuilderDrawPath(self.raw, path.raw(), paint.raw()) };
        self
    }

    /// Draw another display list.
    pub fn draw_display_list(&mut self, display_list: &DisplayList, opacity: f32) -> &mut Self {
        unsafe {
            sys::ImpellerDisplayListBuilderDrawDisplayList(self.raw, display_list.raw(), opacity)
        };
        self
    }

    /// Draw a shadow for a path.
    pub fn draw_shadow(
        &mut self,
        path: &Path,
        color: ImpellerColor,
        elevation: f32,
        transparent_occluder: bool,
        device_pixel_ratio: f32,
    ) -> &mut Self {
        unsafe {
            sys::ImpellerDisplayListBuilderDrawShadow(
                self.raw,
                path.raw(),
                &color,
                elevation,
                transparent_occluder,
                device_pixel_ratio,
            )
        };
        self
    }

    /// Get the raw builder handle.
    pub fn raw(&self) -> sys::ImpellerDisplayListBuilder {
        self.raw
    }
}

impl Default for DisplayListBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for DisplayListBuilder {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerDisplayListBuilderRelease(self.raw);
        }
    }
}
