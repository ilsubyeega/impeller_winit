//! Impeller + Winit Hello World Application
//!
//! A demo app showing how to use Flutter's Impeller renderer with winit on Wayland.

pub mod impeller;
pub mod integration;

use std::time::Instant;

use impeller::{
    DisplayListBuilder, ImpellerBlurStyle, ImpellerColor, ImpellerDrawStyle, ImpellerFillType,
    ImpellerTileMode, Paint, PathBuilder,
};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

/// Application state
pub struct App {
    window: Option<Box<dyn Window>>,
    renderer: Option<Renderer>,
    start_time: Instant,
    frame_count: u64,
}

/// Renderer holding Impeller context and swapchain
pub struct Renderer {
    #[allow(dead_code)] // Context is held to keep it alive for the swapchain
    context: impeller::Context,
    swapchain: impeller::VulkanSwapchain,
}

impl Default for App {
    fn default() -> Self {
        Self {
            window: None,
            renderer: None,
            start_time: Instant::now(),
            frame_count: 0,
        }
    }
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        log::info!("Creating window...");

        // Create window
        let attrs = WindowAttributes::default()
            .with_title("Impeller + Winit Hello World")
            .with_surface_size(winit::dpi::LogicalSize::new(800, 600));

        let window = event_loop
            .create_window(attrs)
            .expect("Failed to create window");

        // Create Impeller renderer
        match integration::create_impeller_swapchain(&*window) {
            Ok((context, swapchain)) => {
                log::info!("Created Impeller Vulkan context and swapchain");
                // Set initial surface size - critical for Wayland
                let size = window.surface_size();
                swapchain.update_surface_size(size.width as i64, size.height as i64);
                log::info!("Set initial swapchain size to {}x{}", size.width, size.height);
                self.renderer = Some(Renderer { context, swapchain });
            }
            Err(e) => {
                log::error!("Failed to create Impeller renderer: {}", e);
            }
        }

        self.window = Some(window);
        self.start_time = Instant::now();
    }

    fn window_event(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                log::info!("Close requested, exiting...");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.render();
                self.frame_count += 1;

                // Request another frame for animation
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::SurfaceResized(size) => {
                log::info!("Window surface resized to {:?}", size);
                // Update swapchain size - critical for Wayland where Vulkan
                // cannot automatically determine the surface size
                if let Some(renderer) = &self.renderer {
                    renderer.swapchain.update_surface_size(size.width as i64, size.height as i64);
                    log::info!("Updated swapchain size to {}x{}", size.width, size.height);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &dyn ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

impl App {
    fn render(&mut self) {
        let renderer = match &self.renderer {
            Some(r) => r,
            None => return,
        };

        // Acquire surface
        let surface = match renderer.swapchain.acquire_next_surface() {
            Ok(s) => s,
            Err(e) => {
                log::error!("Failed to acquire surface: {}", e);
                return;
            }
        };

        // Calculate animation time
        let elapsed = self.start_time.elapsed().as_secs_f32();

        // Get window size for proper scaling
        let (width, height) = if let Some(window) = &self.window {
            let size = window.surface_size();
            (size.width as f32, size.height as f32)
        } else {
            (800.0, 600.0)
        };

        // Build display list with actual window size
        let display_list = build_animated_scene(elapsed, width, height);

        // Draw and present
        let draw_result = surface.draw(&display_list);
        let present_result = surface.present();
        
        if self.frame_count < 5 {
            log::info!("Frame {}: size={}x{}, draw={}, present={}", 
                self.frame_count, width, height, draw_result, present_result);
        }

        // Log FPS every second
        if self.frame_count % 60 == 0 {
            let fps = self.frame_count as f32 / elapsed;
            log::info!("FPS: {:.1}", fps);
        }
    }
}

/// Build an animated scene
pub fn build_animated_scene(time: f32, width: f32, height: f32) -> impeller::DisplayList {
    let mut builder = DisplayListBuilder::new();

    // Clear background with a gradient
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

    // Draw animated circles
    let cx = width / 2.0;
    let cy = height / 2.0;

    // Rotating circles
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

        // Star outline
        paint.set_draw_style(ImpellerDrawStyle::Stroke);
        paint.set_stroke_width(2.0);
        paint.set_color(ImpellerColor::new(1.0, 0.5, 0.0, 1.0));
        b.draw_path(&star, &paint);
    });

    // Bouncing rectangles
    for i in 0..5 {
        let bounce = ((time * 2.0 + i as f32 * 0.5).sin() + 1.0) / 2.0;
        let x = 50.0 + i as f32 * 150.0;
        let y = height - 100.0 - bounce * 200.0;

        let hue = (i as f32 / 5.0 + time * 0.2) % 1.0;
        let color = hsv_to_rgb(hue, 0.7, 1.0);

        let mut paint = Paint::new();
        paint.set_color(color);

        builder.draw_rounded_rect(x, y, 60.0, 60.0, 10.0, &paint);
    }

    // Sine wave
    {
        let mut path_builder = PathBuilder::new();
        let wave_y = height - 50.0;
        let amplitude = 20.0;
        let frequency = 0.02;

        path_builder.move_to(0.0, wave_y + (time * 2.0).sin() * amplitude);

        for x in (0..width as i32).step_by(5) {
            let x = x as f32;
            let y = wave_y + (x * frequency + time * 2.0).sin() * amplitude;
            path_builder.line_to(x, y);
        }

        let wave_path = path_builder.build(ImpellerFillType::NonZero);

        let mut paint = Paint::new();
        paint.set_draw_style(ImpellerDrawStyle::Stroke);
        paint.set_stroke_width(3.0);
        paint.set_color(ImpellerColor::new(0.5, 1.0, 0.8, 0.8));

        builder.draw_path(&wave_path, &paint);
    }

    // Frame counter text placeholder (rectangle)
    {
        let mut paint = Paint::new();
        paint.set_color(ImpellerColor::new(0.0, 0.0, 0.0, 0.5));
        builder.draw_rounded_rect(10.0, 10.0, 120.0, 30.0, 5.0, &paint);

        paint.set_color(ImpellerColor::white());
        // Note: Text rendering would require typography context, showing placeholder
        builder.draw_rect(20.0, 20.0, 100.0, 10.0, &paint);
    }

    builder.build()
}

/// Convert HSV to RGB color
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    log::info!("Starting Impeller + Winit Hello World");

    // Check Impeller version
    match impeller::check_version() {
        Ok(v) => log::info!("Impeller version: {}", v),
        Err(e) => {
            log::error!("Impeller version check failed: {}", e);
            return Err(e.into());
        }
    }

    // Create event loop
    let mut event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    // Run application using run_app_on_demand which doesn't require 'static
    use winit::event_loop::run_on_demand::EventLoopExtRunOnDemand;
    let mut app = App::default();
    event_loop.run_app_on_demand(&mut app)?;

    log::info!("Application exited");
    Ok(())
}
