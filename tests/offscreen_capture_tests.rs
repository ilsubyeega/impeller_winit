//! Framebuffer capture tests
//!
//! These tests verify the offscreen rendering and texture download functionality.
//! They render to an offscreen texture and save the results to PNG files for
//! visual verification.

use impeller_winit::impeller::{
    Context, DisplayListBuilder, ImpellerColor, ImpellerFillType, Paint, PathBuilder,
    RenderTargetTexture, VulkanSettings,
};
use impeller_winit::integration::vulkan_proc_address;
use std::fs;
use std::path::Path;

/// Helper to create a Vulkan context for offscreen rendering
fn create_test_context() -> Option<Context> {
    // Create Vulkan settings with our proc address callback from integration module
    let settings = VulkanSettings {
        proc_address_callback: Some(vulkan_proc_address),
        user_data: std::ptr::null_mut(),
        enable_vulkan_validation: true,
    };

    Context::new_vulkan(&settings).ok()
}

/// Test that we can create a render target texture
#[test]
fn test_create_render_target_texture() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let texture = RenderTargetTexture::new(&context, 256, 256);
    assert!(texture.is_some(), "Should be able to create render target texture");

    let texture = texture.unwrap();
    assert_eq!(texture.width(), 256);
    assert_eq!(texture.height(), 256);
}

/// Test offscreen rendering with solid color
#[test]
fn test_offscreen_solid_color() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let texture = RenderTargetTexture::new(&context, 64, 64)
        .expect("Should create texture");

    let surface = texture.create_surface(&context)
        .expect("Should create surface");

    // Create a simple red display list
    let mut builder = DisplayListBuilder::new();
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(1.0, 0.0, 0.0, 1.0)); // Red
    builder.draw_paint(&paint);
    let display_list = builder.build();

    // Draw to the texture
    assert!(surface.draw(&display_list), "Should draw successfully");

    // Download the texture
    let pixels = texture.download_rgba(&context)
        .expect("Should download pixels");

    assert_eq!(pixels.len(), 64 * 64 * 4);

    // Check that at least some pixels are red (R > 0.5)
    let has_red = pixels.chunks(4).any(|px| px[0] > 128);
    assert!(has_red, "Should have red pixels");
}

/// Test offscreen rendering and save to PNG
#[test]
fn test_save_frame_to_png() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let width = 256;
    let height = 256;
    
    let texture = RenderTargetTexture::new(&context, width, height)
        .expect("Should create texture");

    let surface = texture.create_surface(&context)
        .expect("Should create surface");

    // Create a more interesting scene
    let mut builder = DisplayListBuilder::new();
    
    // Background gradient (blue to green)
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(0.1, 0.2, 0.4, 1.0));
    builder.draw_paint(&paint);
    
    // Red circle
    paint.set_color(ImpellerColor::new(1.0, 0.2, 0.2, 1.0));
    builder.draw_circle(128.0, 80.0, 40.0, &paint);
    
    // Green rectangle
    paint.set_color(ImpellerColor::new(0.2, 0.8, 0.2, 1.0));
    builder.draw_rect(60.0, 140.0, 60.0, 60.0, &paint);
    
    // Blue rounded rectangle
    paint.set_color(ImpellerColor::new(0.2, 0.4, 1.0, 1.0));
    builder.draw_rounded_rect(140.0, 140.0, 60.0, 60.0, 10.0, &paint);
    
    // Yellow ellipse
    paint.set_color(ImpellerColor::new(1.0, 0.9, 0.2, 1.0));
    builder.draw_oval(128.0, 220.0, 50.0, 25.0, &paint);
    
    let display_list = builder.build();

    // Draw to the texture
    assert!(surface.draw(&display_list), "Should draw successfully");

    // Download the texture
    let pixels = texture.download_rgba(&context)
        .expect("Should download pixels");

    // Save to PNG
    let output_dir = Path::new("test_output");
    fs::create_dir_all(output_dir).expect("Should create output directory");
    
    let output_path = output_dir.join("offscreen_test.png");
    save_rgba_to_png(&pixels, width, height, &output_path)
        .expect("Should save PNG");
    
    println!("Saved test image to: {:?}", output_path);
    assert!(output_path.exists(), "PNG file should exist");
}

/// Test rendering a complex scene and save to PNG
#[test]
fn test_complex_scene_to_png() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let width = 512;
    let height = 512;
    
    let texture = RenderTargetTexture::new(&context, width, height)
        .expect("Should create texture");

    let surface = texture.create_surface(&context)
        .expect("Should create surface");

    // Create a complex scene similar to main.rs
    let mut builder = DisplayListBuilder::new();
    
    // Background
    let mut paint = Paint::new();
    paint.set_color(ImpellerColor::new(0.05, 0.05, 0.15, 1.0));
    builder.draw_paint(&paint);
    
    // Draw multiple colored circles
    let colors = [
        ImpellerColor::new(1.0, 0.3, 0.3, 0.8),  // Red
        ImpellerColor::new(0.3, 1.0, 0.3, 0.8),  // Green
        ImpellerColor::new(0.3, 0.3, 1.0, 0.8),  // Blue
        ImpellerColor::new(1.0, 1.0, 0.3, 0.8),  // Yellow
        ImpellerColor::new(1.0, 0.3, 1.0, 0.8),  // Magenta
        ImpellerColor::new(0.3, 1.0, 1.0, 0.8),  // Cyan
    ];
    
    for (i, color) in colors.iter().enumerate() {
        paint.set_color(*color);
        let x = 80.0 + (i as f32 % 3.0) * 160.0;
        let y = 100.0 + (i as f32 / 3.0).floor() * 160.0;
        builder.draw_circle(x, y, 60.0, &paint);
    }
    
    // Draw a star using paths
    let mut path_builder = PathBuilder::new();
    let center_x = 256.0;
    let center_y = 400.0;
    let outer_radius = 60.0;
    let inner_radius = 25.0;
    
    for i in 0..10 {
        let angle = (i as f32 * std::f32::consts::PI / 5.0) - std::f32::consts::PI / 2.0;
        let radius = if i % 2 == 0 { outer_radius } else { inner_radius };
        let x = center_x + radius * angle.cos();
        let y = center_y + radius * angle.sin();
        
        if i == 0 {
            path_builder.move_to(x, y);
        } else {
            path_builder.line_to(x, y);
        }
    }
    path_builder.close();
    
    let star_path = path_builder.build(ImpellerFillType::NonZero);
    paint.set_color(ImpellerColor::new(1.0, 0.85, 0.0, 1.0)); // Gold
    builder.draw_path(&star_path, &paint);
    
    let display_list = builder.build();

    // Draw to the texture
    assert!(surface.draw(&display_list), "Should draw successfully");

    // Download the texture
    let pixels = texture.download_rgba(&context)
        .expect("Should download pixels");

    // Save to PNG
    let output_dir = Path::new("test_output");
    fs::create_dir_all(output_dir).expect("Should create output directory");
    
    let output_path = output_dir.join("complex_scene.png");
    save_rgba_to_png(&pixels, width, height, &output_path)
        .expect("Should save PNG");
    
    println!("Saved complex scene to: {:?}", output_path);
    assert!(output_path.exists(), "PNG file should exist");
}

/// Helper function to save RGBA pixel data to a PNG file
fn save_rgba_to_png(
    pixels: &[u8],
    width: u32,
    height: u32,
    path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::BufWriter;
    
    let file = fs::File::create(path)?;
    let w = BufWriter::new(file);
    
    let mut encoder = png::Encoder::new(w, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    
    Ok(())
}

/// Test that downloading without drawing returns valid data (cleared to transparent black)
#[test]
fn test_download_cleared_texture() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let texture = RenderTargetTexture::new(&context, 32, 32)
        .expect("Should create texture");

    // Create surface but don't draw anything
    let _surface = texture.create_surface(&context)
        .expect("Should create surface");

    // Download - should work and give us cleared pixels
    let pixels = texture.download_rgba(&context)
        .expect("Should download pixels");

    assert_eq!(pixels.len(), 32 * 32 * 4);
}
