//! Integration tests for Impeller rendering
//!
//! These tests verify that the Impeller rendering API works correctly.
//! Note: Direct framebuffer capture is not available because Impeller's
//! swapchain images are marked as "clipped" (meaning we promised never
//! to read them back). For visual verification, the app can be run
//! manually or golden tests could be implemented using Impeller's
//! internal testing framework.

use impeller_winit::impeller::{
    self, DisplayListBuilder, ImpellerBlurStyle, ImpellerColor, ImpellerDrawStyle,
    ImpellerFillType, ImpellerTileMode, Paint, PathBuilder,
};

/// Test that we can check the Impeller version
#[test]
fn test_impeller_version() {
    let result = impeller::check_version();
    assert!(result.is_ok(), "Version check should succeed");
    let version = result.unwrap();
    assert!(version > 0, "Version should be non-zero");
    println!("Impeller version: {}", version);
}

/// Test creating a basic display list with solid color background
#[test]
fn test_display_list_solid_background() {
    let mut builder = DisplayListBuilder::new();
    
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(1.0, 0.0, 0.0, 1.0)); // Red
    builder.draw_paint(&paint);
    
    let display_list = builder.build();
    // If we get here without panic, the test passes
    // The display list is valid and can be drawn
    drop(display_list);
}

/// Test creating a display list with rectangles
#[test]
fn test_display_list_rectangles() {
    let mut builder = DisplayListBuilder::new();
    
    // Background
    let mut bg_paint = Paint::new();
    bg_paint.set_color(ImpellerColor::white());
    builder.draw_paint(&bg_paint);
    
    // Red rectangle
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(1.0, 0.0, 0.0, 1.0));
    builder.draw_rect(10.0, 10.0, 100.0, 100.0, &paint);
    
    // Green rectangle
    paint.set_color(ImpellerColor::new(0.0, 1.0, 0.0, 1.0));
    builder.draw_rect(120.0, 10.0, 100.0, 100.0, &paint);
    
    // Blue rectangle
    paint.set_color(ImpellerColor::new(0.0, 0.0, 1.0, 1.0));
    builder.draw_rect(230.0, 10.0, 100.0, 100.0, &paint);
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test creating a display list with circles
#[test]
fn test_display_list_circles() {
    let mut builder = DisplayListBuilder::new();
    
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(0.5, 0.5, 0.5, 1.0));
    builder.draw_paint(&paint);
    
    // Draw multiple circles
    for i in 0..5 {
        let hue = i as f32 / 5.0;
        paint.set_color(ImpellerColor::new(hue, 1.0 - hue, 0.5, 1.0));
        builder.draw_circle(100.0 + i as f32 * 80.0, 100.0, 30.0, &paint);
    }
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test creating a display list with rounded rectangles
#[test]
fn test_display_list_rounded_rects() {
    let mut builder = DisplayListBuilder::new();
    
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(0.2, 0.2, 0.2, 1.0));
    builder.draw_paint(&paint);
    
    paint.set_color(ImpellerColor::new(1.0, 0.8, 0.2, 1.0));
    builder.draw_rounded_rect(50.0, 50.0, 200.0, 100.0, 15.0, &paint);
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test creating a display list with gradients
#[test]
fn test_display_list_gradients() {
    let mut builder = DisplayListBuilder::new();
    
    // Linear gradient background
    let mut paint = Paint::new();
    let colors = [
        ImpellerColor::new(1.0, 0.0, 0.0, 1.0), // Red
        ImpellerColor::new(0.0, 0.0, 1.0, 1.0), // Blue
    ];
    let stops = [0.0, 1.0];
    paint.set_linear_gradient((0.0, 0.0), (800.0, 600.0), &colors, &stops, ImpellerTileMode::Clamp);
    builder.draw_paint(&paint);
    
    // Radial gradient circle
    let mut circle_paint = Paint::new();
    circle_paint.set_radial_gradient(
        (400.0, 300.0),
        100.0,
        &colors,
        &stops,
        ImpellerTileMode::Clamp,
    );
    builder.draw_circle(400.0, 300.0, 100.0, &circle_paint);
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test creating a display list with paths
#[test]
fn test_display_list_paths() {
    let mut builder = DisplayListBuilder::new();
    
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::white());
    builder.draw_paint(&paint);
    
    // Create a triangle path
    let mut path_builder = PathBuilder::new();
    path_builder.move_to(100.0, 200.0);
    path_builder.line_to(200.0, 50.0);
    path_builder.line_to(300.0, 200.0);
    path_builder.close();
    let triangle = path_builder.build(ImpellerFillType::NonZero);
    
    paint.set_color(ImpellerColor::new(0.0, 0.5, 1.0, 1.0));
    builder.draw_path(&triangle, &paint);
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test creating a display list with stroke style
#[test]
fn test_display_list_strokes() {
    let mut builder = DisplayListBuilder::new();
    
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::white());
    builder.draw_paint(&paint);
    
    // Stroked rectangle
    paint.set_color(ImpellerColor::new(0.0, 0.0, 0.0, 1.0));
    paint.set_draw_style(ImpellerDrawStyle::Stroke);
    paint.set_stroke_width(3.0);
    builder.draw_rect(50.0, 50.0, 200.0, 100.0, &paint);
    
    // Stroked circle
    paint.set_stroke_width(5.0);
    builder.draw_circle(400.0, 100.0, 50.0, &paint);
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test creating a display list with blur effects
#[test]
fn test_display_list_blur() {
    let mut builder = DisplayListBuilder::new();
    
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(0.1, 0.1, 0.1, 1.0));
    builder.draw_paint(&paint);
    
    paint.set_color(ImpellerColor::new(1.0, 0.5, 0.0, 1.0));
    paint.set_blur(ImpellerBlurStyle::Normal, 10.0);
    builder.draw_circle(200.0, 200.0, 80.0, &paint);
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test transform operations (save/restore, translate, rotate, scale)
#[test]
fn test_display_list_transforms() {
    let mut builder = DisplayListBuilder::new();
    
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::white());
    builder.draw_paint(&paint);
    
    // Test save/restore with transforms
    builder.with_save(|b| {
        b.translate(200.0, 200.0);
        b.rotate(45.0);
        b.scale(2.0, 2.0);
        
        let mut p = Paint::new();
        p.set_color(ImpellerColor::new(1.0, 0.0, 0.0, 1.0));
        b.draw_rect(-25.0, -25.0, 50.0, 50.0, &p);
    });
    
    // Draw another shape to verify restore worked
    paint.set_color(ImpellerColor::new(0.0, 1.0, 0.0, 1.0));
    builder.draw_rect(50.0, 50.0, 50.0, 50.0, &paint);
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test the star path helper function
#[test]
fn test_star_path() {
    let star = impeller::star_path(100.0, 100.0, 50.0, 25.0, 5);
    
    let mut builder = DisplayListBuilder::new();
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(1.0, 0.9, 0.2, 1.0));
    builder.draw_path(&star, &paint);
    
    let display_list = builder.build();
    drop(display_list);
}

/// Test creating multiple display lists
#[test]
fn test_multiple_display_lists() {
    let lists: Vec<_> = (0..10)
        .map(|i| {
            let mut builder = DisplayListBuilder::new();
            let mut paint = Paint::new();
            paint.set_color(ImpellerColor::new(i as f32 / 10.0, 0.5, 0.5, 1.0));
            builder.draw_circle(100.0, 100.0, 50.0, &paint);
            builder.build()
        })
        .collect();
    
    assert_eq!(lists.len(), 10);
}

/// Test ImpellerColor helper functions
#[test]
fn test_impeller_color() {
    let white = ImpellerColor::white();
    assert_eq!(white.red, 1.0);
    assert_eq!(white.green, 1.0);
    assert_eq!(white.blue, 1.0);
    assert_eq!(white.alpha, 1.0);
    
    let black = ImpellerColor::black();
    assert_eq!(black.red, 0.0);
    assert_eq!(black.green, 0.0);
    assert_eq!(black.blue, 0.0);
    assert_eq!(black.alpha, 1.0);
    
    let custom = ImpellerColor::new(0.5, 0.6, 0.7, 0.8);
    assert_eq!(custom.red, 0.5);
    assert_eq!(custom.green, 0.6);
    assert_eq!(custom.blue, 0.7);
    assert_eq!(custom.alpha, 0.8);
}

/// Test building a complex animated scene (like the main app)
#[test]
fn test_animated_scene() {
    let width = 800.0;
    let height = 600.0;
    let time = 1.5; // Simulated time
    
    let mut builder = DisplayListBuilder::new();
    
    // Background gradient
    let bg_paint = {
        let mut paint = Paint::new();
        let colors = [
            ImpellerColor::new(0.1, 0.1, 0.2, 1.0),
            ImpellerColor::new(0.2, 0.1, 0.3, 1.0),
        ];
        let stops = [0.0, 1.0];
        paint.set_linear_gradient((0.0, 0.0), (width, height), &colors, &stops, ImpellerTileMode::Clamp);
        paint
    };
    builder.draw_paint(&bg_paint);
    
    let cx = width / 2.0;
    let cy = height / 2.0;
    
    // Animated circles
    for i in 0..8 {
        let angle = (i as f32 / 8.0) * std::f32::consts::TAU + time * 0.5;
        let radius = 150.0 + (time * 2.0 + i as f32).sin() * 30.0;
        let x = cx + radius * angle.cos();
        let y = cy + radius * angle.sin();
        
        let hue = (i as f32 / 8.0 + time * 0.1) % 1.0;
        let color = hsv_to_rgb(hue, 0.8, 0.9);
        
        let mut paint = Paint::new();
        paint.set_color(color);
        paint.set_blur(ImpellerBlurStyle::Normal, 5.0);
        
        builder.draw_circle(x, y, 30.0 + (time * 3.0).sin() * 10.0, &paint);
    }
    
    // Center pulsing circle
    {
        let pulse = (time * 2.0).sin() * 0.3 + 0.7;
        let mut paint = Paint::new();
        let colors = [
            ImpellerColor::new(1.0, 0.3, 0.5, pulse),
            ImpellerColor::new(0.3, 0.5, 1.0, pulse),
        ];
        let stops = [0.0, 1.0];
        paint.set_radial_gradient((cx, cy), 80.0, &colors, &stops, ImpellerTileMode::Clamp);
        builder.draw_circle(cx, cy, 80.0, &paint);
    }
    
    // Rotating star
    builder.with_save(|b| {
        b.translate(cx, cy);
        b.rotate(time * 45.0);
        b.translate(-cx, -cy);
        
        let star = impeller::star_path(cx, cy, 60.0, 25.0, 5);
        let mut paint = Paint::new();
        paint.set_color(ImpellerColor::new(1.0, 0.9, 0.2, 1.0));
        b.draw_path(&star, &paint);
    });
    
    let display_list = builder.build();
    drop(display_list);
}

/// Helper function to convert HSV to RGB
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> ImpellerColor {
    let c = v * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = v - c;
    
    let (r, g, b) = match (h * 6.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    
    ImpellerColor::new(r + m, g + m, b + m, 1.0)
}
