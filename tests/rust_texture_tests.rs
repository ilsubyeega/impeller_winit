//! Tests for Rust-managed Vulkan textures
//!
//! These tests verify that we can create and manipulate Vulkan textures
//! directly from Rust, independent of Impeller's internal texture management.

use impeller_winit::impeller::{
    Context, RustManagedTexture, TextureCompositor, VulkanDevice, VulkanSettings,
};
use impeller_winit::integration::vulkan_proc_address;
use std::fs;
use std::path::Path;
use std::sync::Arc;

/// Helper to create a Vulkan context for testing
fn create_test_context() -> Option<Context> {
    let settings = VulkanSettings {
        proc_address_callback: Some(vulkan_proc_address),
        user_data: std::ptr::null_mut(),
        enable_vulkan_validation: true,
    };

    Context::new_vulkan(&settings).ok()
}

/// Generate a colorful gradient pattern
fn generate_gradient_pattern(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            // Create a rainbow gradient
            let r = ((x as f32 / width as f32) * 255.0) as u8;
            let g = ((y as f32 / height as f32) * 255.0) as u8;
            let b = (((x + y) as f32 / (width + height) as f32) * 255.0) as u8;
            pixels[idx] = r;
            pixels[idx + 1] = g;
            pixels[idx + 2] = b;
            pixels[idx + 3] = 255;
        }
    }
    pixels
}

/// Generate a checkerboard pattern
fn generate_checkerboard(width: u32, height: u32, tile_size: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let tile_x = x / tile_size;
            let tile_y = y / tile_size;
            let is_white = (tile_x + tile_y) % 2 == 0;
            let color = if is_white { 240 } else { 30 };
            pixels[idx] = color;
            pixels[idx + 1] = color;
            pixels[idx + 2] = color;
            pixels[idx + 3] = 255;
        }
    }
    pixels
}

/// Generate concentric circles pattern
fn generate_circles(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    let max_dist = (cx * cx + cy * cy).sqrt();
    
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let normalized = dist / max_dist;
            
            // Create colorful rings
            let ring = (normalized * 10.0) as u32;
            let (r, g, b) = match ring % 5 {
                0 => (255, 100, 100),
                1 => (100, 255, 100),
                2 => (100, 100, 255),
                3 => (255, 255, 100),
                _ => (255, 100, 255),
            };
            
            // Add some radial shading
            let shade = 1.0 - normalized * 0.3;
            pixels[idx] = (r as f32 * shade) as u8;
            pixels[idx + 1] = (g as f32 * shade) as u8;
            pixels[idx + 2] = (b as f32 * shade) as u8;
            pixels[idx + 3] = 255;
        }
    }
    pixels
}

/// Generate a star burst pattern
fn generate_starburst(width: u32, height: u32, rays: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            
            // Calculate angle and distance
            let angle = dy.atan2(dx);
            let dist = (dx * dx + dy * dy).sqrt();
            let max_dist = (cx.min(cy)) as f32;
            let normalized_dist = (dist / max_dist).min(1.0);
            
            // Create rays based on angle
            let ray_angle = (angle * rays as f32 / std::f32::consts::PI).sin().abs();
            
            // Color based on angle sector
            let sector = ((angle + std::f32::consts::PI) / (2.0 * std::f32::consts::PI) * 6.0) as u32;
            let (base_r, base_g, base_b) = match sector % 6 {
                0 => (255, 0, 0),
                1 => (255, 128, 0),
                2 => (255, 255, 0),
                3 => (0, 255, 0),
                4 => (0, 128, 255),
                _ => (128, 0, 255),
            };
            
            // Mix with ray pattern and apply distance fade
            let intensity = ray_angle * (1.0 - normalized_dist * 0.5);
            let bg = 20.0;
            pixels[idx] = (bg + (base_r as f32 - bg) * intensity) as u8;
            pixels[idx + 1] = (bg + (base_g as f32 - bg) * intensity) as u8;
            pixels[idx + 2] = (bg + (base_b as f32 - bg) * intensity) as u8;
            pixels[idx + 3] = 255;
        }
    }
    pixels
}

/// Generate a plasma/noise-like pattern
fn generate_plasma(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            
            let fx = x as f32 / width as f32;
            let fy = y as f32 / height as f32;
            
            // Multiple overlapping sine waves
            let v1 = (fx * 10.0).sin();
            let v2 = (fy * 10.0).sin();
            let v3 = ((fx + fy) * 10.0).sin();
            let v4 = ((fx * fx + fy * fy).sqrt() * 10.0).sin();
            
            let v = (v1 + v2 + v3 + v4) / 4.0;
            let normalized = (v + 1.0) / 2.0; // 0 to 1
            
            // Map to colorful palette
            let r = ((normalized * std::f32::consts::PI * 2.0).sin() * 0.5 + 0.5) * 255.0;
            let g = ((normalized * std::f32::consts::PI * 2.0 + 2.0).sin() * 0.5 + 0.5) * 255.0;
            let b = ((normalized * std::f32::consts::PI * 2.0 + 4.0).sin() * 0.5 + 0.5) * 255.0;
            
            pixels[idx] = r as u8;
            pixels[idx + 1] = g as u8;
            pixels[idx + 2] = b as u8;
            pixels[idx + 3] = 255;
        }
    }
    pixels
}

/// Generate a mandelbrot fractal pattern
fn generate_mandelbrot(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let max_iter = 100;
    
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            
            // Map pixel to complex plane (-2.5 to 1.0, -1.0 to 1.0)
            let c_re = (x as f32 / width as f32) * 3.5 - 2.5;
            let c_im = (y as f32 / height as f32) * 2.0 - 1.0;
            
            let mut z_re = 0.0f32;
            let mut z_im = 0.0f32;
            let mut iter = 0u32;
            
            while z_re * z_re + z_im * z_im <= 4.0 && iter < max_iter {
                let new_re = z_re * z_re - z_im * z_im + c_re;
                let new_im = 2.0 * z_re * z_im + c_im;
                z_re = new_re;
                z_im = new_im;
                iter += 1;
            }
            
            if iter == max_iter {
                // Inside the set - black
                pixels[idx] = 0;
                pixels[idx + 1] = 0;
                pixels[idx + 2] = 0;
            } else {
                // Outside - color based on iteration count
                let t = iter as f32 / max_iter as f32;
                pixels[idx] = (9.0 * (1.0 - t) * t * t * t * 255.0) as u8;
                pixels[idx + 1] = (15.0 * (1.0 - t) * (1.0 - t) * t * t * 255.0) as u8;
                pixels[idx + 2] = (8.5 * (1.0 - t) * (1.0 - t) * (1.0 - t) * t * 255.0) as u8;
            }
            pixels[idx + 3] = 255;
        }
    }
    pixels
}

/// Test creating a VulkanDevice from Impeller context
#[test]
fn test_vulkan_device_creation() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let device = VulkanDevice::from_impeller_context(&context);
    assert!(device.is_ok(), "Should create VulkanDevice from Impeller context");
}

/// Test creating a Rust-managed texture
#[test]
fn test_rust_texture_creation() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let device = Arc::new(
        VulkanDevice::from_impeller_context(&context)
            .expect("Should create VulkanDevice")
    );

    let texture = RustManagedTexture::new(device, 256, 256);
    assert!(texture.is_ok(), "Should create RustManagedTexture");

    let texture = texture.unwrap();
    assert_eq!(texture.size(), (256, 256));
}

/// Test clearing and downloading texture
#[test]
fn test_texture_clear_and_download() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let device = Arc::new(
        VulkanDevice::from_impeller_context(&context)
            .expect("Should create VulkanDevice")
    );

    let mut texture = RustManagedTexture::new(device, 64, 64)
        .expect("Should create texture");

    // Clear to red
    texture.clear(1.0, 0.0, 0.0, 1.0).expect("Should clear texture");

    // Download pixels
    let pixels = texture.download_rgba().expect("Should download pixels");

    assert_eq!(pixels.len(), 64 * 64 * 4);

    // Check that pixels are red (RGBA format, so R should be high)
    // Note: Due to format conversions, we check that red channel is dominant
    let first_pixel = &pixels[0..4];
    assert!(first_pixel[0] > 200, "Red channel should be high: {}", first_pixel[0]);
    assert!(first_pixel[1] < 50, "Green channel should be low: {}", first_pixel[1]);
    assert!(first_pixel[2] < 50, "Blue channel should be low: {}", first_pixel[2]);
}

/// Test TextureCompositor
#[test]
fn test_texture_compositor() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let mut compositor = TextureCompositor::new(&context)
        .expect("Should create compositor");

    // Create capture texture
    let texture = compositor.ensure_capture_texture(512, 512)
        .expect("Should create capture texture");

    assert_eq!(texture.size(), (512, 512));

    // Clear it
    texture.clear(0.0, 1.0, 0.0, 1.0).expect("Should clear");

    // Download and verify
    let pixels = texture.download_rgba().expect("Should download");
    assert_eq!(pixels.len(), 512 * 512 * 4);
}

/// Test saving Rust-managed texture to PNG
#[test]
fn test_rust_texture_to_png() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let device = Arc::new(
        VulkanDevice::from_impeller_context(&context)
            .expect("Should create VulkanDevice")
    );

    let output_dir = Path::new("test_output");
    fs::create_dir_all(output_dir).expect("Should create output directory");
    
    // Test 1: Gradient pattern
    {
        let mut texture = RustManagedTexture::new(Arc::clone(&device), 512, 512)
            .expect("Should create texture");
        let pixels = generate_gradient_pattern(512, 512);
        texture.upload_rgba(&pixels).expect("Should upload pixels");
        let downloaded = texture.download_rgba().expect("Should download");
        
        let output_path = output_dir.join("rust_gradient.png");
        save_rgba_to_png(&downloaded, 512, 512, &output_path).expect("Should save");
        println!("Saved gradient to: {:?}", output_path);
        assert!(output_path.exists());
    }
    
    // Test 2: Checkerboard pattern
    {
        let mut texture = RustManagedTexture::new(Arc::clone(&device), 512, 512)
            .expect("Should create texture");
        let pixels = generate_checkerboard(512, 512, 32);
        texture.upload_rgba(&pixels).expect("Should upload pixels");
        let downloaded = texture.download_rgba().expect("Should download");
        
        let output_path = output_dir.join("rust_checkerboard.png");
        save_rgba_to_png(&downloaded, 512, 512, &output_path).expect("Should save");
        println!("Saved checkerboard to: {:?}", output_path);
        assert!(output_path.exists());
    }
    
    // Test 3: Concentric circles
    {
        let mut texture = RustManagedTexture::new(Arc::clone(&device), 512, 512)
            .expect("Should create texture");
        let pixels = generate_circles(512, 512);
        texture.upload_rgba(&pixels).expect("Should upload pixels");
        let downloaded = texture.download_rgba().expect("Should download");
        
        let output_path = output_dir.join("rust_circles.png");
        save_rgba_to_png(&downloaded, 512, 512, &output_path).expect("Should save");
        println!("Saved circles to: {:?}", output_path);
        assert!(output_path.exists());
    }
    
    // Test 4: Starburst
    {
        let mut texture = RustManagedTexture::new(Arc::clone(&device), 512, 512)
            .expect("Should create texture");
        let pixels = generate_starburst(512, 512, 12);
        texture.upload_rgba(&pixels).expect("Should upload pixels");
        let downloaded = texture.download_rgba().expect("Should download");
        
        let output_path = output_dir.join("rust_starburst.png");
        save_rgba_to_png(&downloaded, 512, 512, &output_path).expect("Should save");
        println!("Saved starburst to: {:?}", output_path);
        assert!(output_path.exists());
    }
    
    // Test 5: Plasma
    {
        let mut texture = RustManagedTexture::new(Arc::clone(&device), 512, 512)
            .expect("Should create texture");
        let pixels = generate_plasma(512, 512);
        texture.upload_rgba(&pixels).expect("Should upload pixels");
        let downloaded = texture.download_rgba().expect("Should download");
        
        let output_path = output_dir.join("rust_plasma.png");
        save_rgba_to_png(&downloaded, 512, 512, &output_path).expect("Should save");
        println!("Saved plasma to: {:?}", output_path);
        assert!(output_path.exists());
    }
    
    // Test 6: Mandelbrot fractal
    {
        let mut texture = RustManagedTexture::new(Arc::clone(&device), 512, 512)
            .expect("Should create texture");
        let pixels = generate_mandelbrot(512, 512);
        texture.upload_rgba(&pixels).expect("Should upload pixels");
        let downloaded = texture.download_rgba().expect("Should download");
        
        let output_path = output_dir.join("rust_mandelbrot.png");
        save_rgba_to_png(&downloaded, 512, 512, &output_path).expect("Should save");
        println!("Saved mandelbrot to: {:?}", output_path);
        assert!(output_path.exists());
    }
}

/// Test multiple texture resizes
#[test]
fn test_texture_resize() {
    let context = match create_test_context() {
        Some(ctx) => ctx,
        None => {
            println!("Skipping test: could not create Vulkan context");
            return;
        }
    };

    let mut compositor = TextureCompositor::new(&context)
        .expect("Should create compositor");

    // Create at one size
    {
        let texture = compositor.ensure_capture_texture(256, 256)
            .expect("Should create texture");
        assert_eq!(texture.size(), (256, 256));
        texture.clear(1.0, 0.0, 0.0, 1.0).expect("Should clear");
    }

    // Resize to different size
    {
        let texture = compositor.ensure_capture_texture(512, 384)
            .expect("Should create texture");
        assert_eq!(texture.size(), (512, 384));
        texture.clear(0.0, 1.0, 0.0, 1.0).expect("Should clear");
    }

    // Same size should reuse
    {
        let texture = compositor.ensure_capture_texture(512, 384)
            .expect("Should create texture");
        assert_eq!(texture.size(), (512, 384));
    }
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
