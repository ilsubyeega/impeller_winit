//! Impeller Path and PathBuilder wrappers

use super::sys::{self, ImpellerFillType, ImpellerPoint, ImpellerRect, ImpellerRoundingRadii};

/// An immutable 2D path.
pub struct Path {
    raw: sys::ImpellerPath,
}

impl Path {
    /// Get the conservative bounds of the path.
    pub fn bounds(&self) -> ImpellerRect {
        let mut bounds = ImpellerRect::default();
        unsafe { sys::ImpellerPathGetBounds(self.raw, &mut bounds) };
        bounds
    }

    /// Get the raw path handle.
    pub fn raw(&self) -> sys::ImpellerPath {
        self.raw
    }
}

impl Drop for Path {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerPathRelease(self.raw);
        }
    }
}

impl Clone for Path {
    fn clone(&self) -> Self {
        unsafe {
            sys::ImpellerPathRetain(self.raw);
        }
        Self { raw: self.raw }
    }
}

/// Builder for creating paths.
pub struct PathBuilder {
    raw: sys::ImpellerPathBuilder,
}

impl PathBuilder {
    /// Create a new path builder.
    pub fn new() -> Self {
        let raw = unsafe { sys::ImpellerPathBuilderNew() };
        assert!(!raw.is_null(), "Failed to create path builder");
        Self { raw }
    }

    /// Move the cursor to the specified location.
    pub fn move_to(&mut self, x: f32, y: f32) -> &mut Self {
        let point = ImpellerPoint { x, y };
        unsafe { sys::ImpellerPathBuilderMoveTo(self.raw, &point) };
        self
    }

    /// Add a line from the cursor to the specified location.
    pub fn line_to(&mut self, x: f32, y: f32) -> &mut Self {
        let point = ImpellerPoint { x, y };
        unsafe { sys::ImpellerPathBuilderLineTo(self.raw, &point) };
        self
    }

    /// Add a quadratic Bézier curve.
    pub fn quadratic_to(&mut self, cpx: f32, cpy: f32, x: f32, y: f32) -> &mut Self {
        let cp = ImpellerPoint { x: cpx, y: cpy };
        let end = ImpellerPoint { x, y };
        unsafe { sys::ImpellerPathBuilderQuadraticCurveTo(self.raw, &cp, &end) };
        self
    }

    /// Add a cubic Bézier curve.
    pub fn cubic_to(
        &mut self,
        cp1x: f32,
        cp1y: f32,
        cp2x: f32,
        cp2y: f32,
        x: f32,
        y: f32,
    ) -> &mut Self {
        let cp1 = ImpellerPoint { x: cp1x, y: cp1y };
        let cp2 = ImpellerPoint { x: cp2x, y: cp2y };
        let end = ImpellerPoint { x, y };
        unsafe { sys::ImpellerPathBuilderCubicCurveTo(self.raw, &cp1, &cp2, &end) };
        self
    }

    /// Add a rectangle.
    pub fn add_rect(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        let rect = ImpellerRect { x, y, width, height };
        unsafe { sys::ImpellerPathBuilderAddRect(self.raw, &rect) };
        self
    }

    /// Add an oval within the specified bounds.
    pub fn add_oval(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        let bounds = ImpellerRect { x, y, width, height };
        unsafe { sys::ImpellerPathBuilderAddOval(self.raw, &bounds) };
        self
    }

    /// Add a circle.
    pub fn add_circle(&mut self, cx: f32, cy: f32, radius: f32) -> &mut Self {
        self.add_oval(cx - radius, cy - radius, radius * 2.0, radius * 2.0)
    }

    /// Add an arc.
    pub fn add_arc(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        start_degrees: f32,
        end_degrees: f32,
    ) -> &mut Self {
        let bounds = ImpellerRect { x, y, width, height };
        unsafe { sys::ImpellerPathBuilderAddArc(self.raw, &bounds, start_degrees, end_degrees) };
        self
    }

    /// Add a rounded rectangle.
    pub fn add_rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
    ) -> &mut Self {
        let rect = ImpellerRect { x, y, width, height };
        let radii = ImpellerRoundingRadii {
            top_left: ImpellerPoint { x: radius, y: radius },
            top_right: ImpellerPoint { x: radius, y: radius },
            bottom_left: ImpellerPoint { x: radius, y: radius },
            bottom_right: ImpellerPoint { x: radius, y: radius },
        };
        unsafe { sys::ImpellerPathBuilderAddRoundedRect(self.raw, &rect, &radii) };
        self
    }

    /// Add a rounded rectangle with custom radii for each corner.
    pub fn add_rounded_rect_radii(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radii: ImpellerRoundingRadii,
    ) -> &mut Self {
        let rect = ImpellerRect { x, y, width, height };
        unsafe { sys::ImpellerPathBuilderAddRoundedRect(self.raw, &rect, &radii) };
        self
    }

    /// Close the current subpath.
    pub fn close(&mut self) -> &mut Self {
        unsafe { sys::ImpellerPathBuilderClose(self.raw) };
        self
    }

    /// Build the path, consuming the builder.
    pub fn build(self, fill_type: ImpellerFillType) -> Path {
        let raw = unsafe { sys::ImpellerPathBuilderTakePathNew(self.raw, fill_type) };
        assert!(!raw.is_null(), "Failed to build path");
        // Note: the builder is consumed, so we need to handle cleanup differently
        std::mem::forget(self); // Don't double-release
        Path { raw }
    }

    /// Copy the current path state without consuming the builder.
    pub fn copy_path(&self, fill_type: ImpellerFillType) -> Path {
        let raw = unsafe { sys::ImpellerPathBuilderCopyPathNew(self.raw, fill_type) };
        assert!(!raw.is_null(), "Failed to copy path");
        Path { raw }
    }
}

impl Default for PathBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PathBuilder {
    fn drop(&mut self) {
        unsafe {
            sys::ImpellerPathBuilderRelease(self.raw);
        }
    }
}

/// Helper to build a star path
pub fn star_path(cx: f32, cy: f32, outer_radius: f32, inner_radius: f32, points: u32) -> Path {
    let mut builder = PathBuilder::new();
    let angle_step = std::f32::consts::PI / points as f32;

    for i in 0..(points * 2) {
        let radius = if i % 2 == 0 { outer_radius } else { inner_radius };
        let angle = (i as f32) * angle_step - std::f32::consts::FRAC_PI_2;
        let x = cx + radius * angle.cos();
        let y = cy + radius * angle.sin();

        if i == 0 {
            builder.move_to(x, y);
        } else {
            builder.line_to(x, y);
        }
    }

    builder.close();
    builder.build(ImpellerFillType::NonZero)
}
