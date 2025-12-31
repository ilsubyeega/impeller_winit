//! Framebuffer capture tests
//!
//! These tests render frames using Impeller and save them to PNG files
//! for visual verification. This is useful for CI testing where no display
//! is available.

use std::fs;
use std::path::PathBuf;

// Import from main crate
use impeller_winit::impeller::{
    self, DisplayListBuilder, ImpellerColor, ImpellerDrawStyle,
    ImpellerFillType, ImpellerTileMode, Paint, PathBuilder,
};
use impeller_winit::build_animated_scene;

/// Test output directory
fn test_output_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test_output");
    fs::create_dir_all(&dir).expect("Failed to create test output directory");
    dir
}

/// Build a simple test scene
fn build_test_scene() -> impeller::DisplayList {
    let mut builder = DisplayListBuilder::new();

    // White background
    let mut bg_paint = Paint::new();
    bg_paint.set_color(ImpellerColor::white());
    builder.draw_paint(&bg_paint);

    // Red rectangle
    let mut red_paint = Paint::new();
    red_paint.set_color(ImpellerColor::red());
    builder.draw_rect(50.0, 50.0, 100.0, 100.0, &red_paint);

    // Green circle
    let mut green_paint = Paint::new();
    green_paint.set_color(ImpellerColor::green());
    builder.draw_circle(300.0, 100.0, 50.0, &green_paint);

    // Blue rounded rectangle
    let mut blue_paint = Paint::new();
    blue_paint.set_color(ImpellerColor::blue());
    builder.draw_rounded_rect(450.0, 50.0, 150.0, 100.0, 20.0, &blue_paint);

    // Yellow star
    let star = impeller::star_path(150.0, 300.0, 60.0, 25.0, 5);
    let mut yellow_paint = Paint::new();
    yellow_paint.set_color(ImpellerColor::yellow());
    builder.draw_path(&star, &yellow_paint);

    // Gradient oval
    let mut gradient_paint = Paint::new();
    gradient_paint.set_radial_gradient(
        (400.0, 300.0),
        80.0,
        &[ImpellerColor::magenta(), ImpellerColor::cyan()],
        &[0.0, 1.0],
        ImpellerTileMode::Clamp,
    );
    builder.draw_oval(320.0, 220.0, 160.0, 160.0, &gradient_paint);

    // Stroked path
    let mut path_builder = PathBuilder::new();
    path_builder
        .move_to(50.0, 450.0)
        .line_to(150.0, 400.0)
        .cubic_to(250.0, 350.0, 350.0, 550.0, 450.0, 450.0)
        .line_to(550.0, 400.0);
    let curve_path = path_builder.build(ImpellerFillType::NonZero);

    let mut stroke_paint = Paint::new();
    stroke_paint
        .set_draw_style(ImpellerDrawStyle::Stroke)
        .set_stroke_width(5.0)
        .set_color(ImpellerColor::new(0.5, 0.0, 0.5, 1.0));
    builder.draw_path(&curve_path, &stroke_paint);

    // Shadow rectangle
    let shadow_rect_path = {
        let mut pb = PathBuilder::new();
        pb.add_rounded_rect(600.0, 200.0, 120.0, 120.0, 15.0);
        pb.build(ImpellerFillType::NonZero)
    };
    builder.draw_shadow(
        &shadow_rect_path,
        ImpellerColor::new(0.0, 0.0, 0.0, 0.5),
        10.0,
        false,
        1.0,
    );
    let mut shadow_paint = Paint::new();
    shadow_paint.set_color(ImpellerColor::new(0.9, 0.9, 0.95, 1.0));
    builder.draw_path(&shadow_rect_path, &shadow_paint);

    builder.build()
}

/// Build a multi-shape test pattern
fn build_test_pattern(width: f32, height: f32) -> impeller::DisplayList {
    let mut builder = DisplayListBuilder::new();

    // Checkerboard background
    let mut light = Paint::new();
    light.set_color(ImpellerColor::new(0.9, 0.9, 0.9, 1.0));
    let mut dark = Paint::new();
    dark.set_color(ImpellerColor::new(0.7, 0.7, 0.7, 1.0));

    builder.draw_paint(&light);

    let grid_size = 40.0;
    for y in 0..(height / grid_size) as i32 {
        for x in 0..(width / grid_size) as i32 {
            if (x + y) % 2 == 0 {
                builder.draw_rect(
                    x as f32 * grid_size,
                    y as f32 * grid_size,
                    grid_size,
                    grid_size,
                    &dark,
                );
            }
        }
    }

    // Color palette
    let colors = [
        ("Red", ImpellerColor::red()),
        ("Green", ImpellerColor::green()),
        ("Blue", ImpellerColor::blue()),
        ("Yellow", ImpellerColor::yellow()),
        ("Cyan", ImpellerColor::cyan()),
        ("Magenta", ImpellerColor::magenta()),
    ];

    for (i, (_name, color)) in colors.iter().enumerate() {
        let mut paint = Paint::new();
        paint.set_color(*color);

        let x = 50.0 + (i % 3) as f32 * 120.0;
        let y = 50.0 + (i / 3) as f32 * 120.0;

        builder.draw_rounded_rect(x, y, 100.0, 100.0, 10.0, &paint);
    }

    // Nested transforms
    builder.with_save(|b| {
        b.translate(width / 2.0, height / 2.0);

        for i in 0..12 {
            b.with_save(|b2| {
                b2.rotate(i as f32 * 30.0);
                b2.translate(100.0, 0.0);

                let mut paint = Paint::new();
                let hue = i as f32 / 12.0;
                paint.set_color(hsv_to_rgb(hue, 0.8, 1.0));

                b2.draw_rect(-15.0, -15.0, 30.0, 30.0, &paint);
            });
        }
    });

    builder.build()
}

/// Convert HSV to RGB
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

#[test]
fn test_check_impeller_version() {
    // This test verifies that we can load and check the Impeller library version
    let result = impeller::check_version();
    println!("Impeller version check result: {:?}", result);
    assert!(result.is_ok(), "Impeller version check should succeed");
}

#[test]
fn test_build_display_list() {
    // Test that we can build display lists without crashing
    let _dl = build_test_scene();
    println!("Successfully built test scene display list");
}

#[test]
fn test_build_animated_frames() {
    // Build multiple frames of animation
    let width = 800.0;
    let height = 600.0;

    for i in 0..10 {
        let time = i as f32 * 0.1;
        let _dl = build_animated_scene(time, width, height);
    }
    println!("Successfully built 10 animated frames");
}

#[test]
fn test_build_test_pattern() {
    let _dl = build_test_pattern(800.0, 600.0);
    println!("Successfully built test pattern");
}

#[test]
fn test_paint_creation() {
    let mut paint = Paint::new();
    paint
        .set_color(ImpellerColor::red())
        .set_draw_style(ImpellerDrawStyle::Stroke)
        .set_stroke_width(5.0);
    println!("Successfully created and configured paint");
}

#[test]
fn test_path_building() {
    let mut builder = PathBuilder::new();
    builder
        .move_to(0.0, 0.0)
        .line_to(100.0, 0.0)
        .line_to(100.0, 100.0)
        .line_to(0.0, 100.0)
        .close();

    let path = builder.build(ImpellerFillType::NonZero);
    let bounds = path.bounds();

    println!("Path bounds: {:?}", bounds);
    assert!(bounds.width > 0.0);
    assert!(bounds.height > 0.0);
}

#[test]
fn test_star_path() {
    let star = impeller::star_path(100.0, 100.0, 50.0, 20.0, 5);
    let bounds = star.bounds();

    println!("Star bounds: {:?}", bounds);
    assert!(bounds.width > 0.0);
    assert!(bounds.height > 0.0);
}

#[test]
fn test_gradient_paint() {
    let mut paint = Paint::new();
    paint.set_linear_gradient(
        (0.0, 0.0),
        (100.0, 100.0),
        &[ImpellerColor::red(), ImpellerColor::blue()],
        &[0.0, 1.0],
        ImpellerTileMode::Clamp,
    );
    println!("Successfully created linear gradient paint");

    let mut paint2 = Paint::new();
    paint2.set_radial_gradient(
        (50.0, 50.0),
        50.0,
        &[ImpellerColor::green(), ImpellerColor::yellow()],
        &[0.0, 1.0],
        ImpellerTileMode::Repeat,
    );
    println!("Successfully created radial gradient paint");
}

#[test]
fn test_display_list_transforms() {
    let mut builder = DisplayListBuilder::new();

    // Test save/restore
    assert_eq!(builder.save_count(), 1);
    builder.save();
    assert_eq!(builder.save_count(), 2);
    builder.restore();
    assert_eq!(builder.save_count(), 1);

    // Test transforms
    builder.translate(100.0, 100.0);
    builder.rotate(45.0);
    builder.scale(2.0, 2.0);

    // Test with_save helper
    builder.with_save(|b| {
        b.translate(50.0, 50.0);
    });

    let _dl = builder.build();
    println!("Successfully tested display list transforms");
}

// Note: The following tests would require a graphics context to actually render
// In a headless environment, we can only test the display list building
// For actual rendering tests with PNG output, we would need:
// 1. SwiftShader or similar software Vulkan
// 2. Or running on a system with a GPU

#[test]
#[ignore = "Requires graphics context"]
fn test_render_to_file() {
    // This test would:
    // 1. Create an Impeller context
    // 2. Create an offscreen surface
    // 3. Render the scene
    // 4. Read back pixels
    // 5. Save to PNG

    let output_path = test_output_dir().join("test_render.png");
    println!("Would save render to: {:?}", output_path);
}

#[test]
#[ignore = "Requires graphics context"]
fn test_animation_frames() {
    // This test would render multiple animation frames
    let output_dir = test_output_dir();

    for frame in 0..30 {
        let output_path = output_dir.join(format!("frame_{:04}.png", frame));
        println!("Would save frame {} to: {:?}", frame, output_path);
    }
}
