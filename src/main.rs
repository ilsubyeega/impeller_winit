//! Impeller + Winit Hello World Application
//!
//! A demo app showing how to use Flutter's Impeller renderer with winit on Wayland.

use std::time::Instant;

use impeller_winit::impeller::{self, Context, VulkanSwapchain};
use impeller_winit::integration;
use impeller_winit::{build_animated_scene, DisplayList};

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
    context: Context,
    swapchain: VulkanSwapchain,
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

        // Build display list with actual window size (reuse from library)
        let display_list: DisplayList = build_animated_scene(elapsed, width, height);

        // Draw and present
        let draw_result = surface.draw(&display_list);
        let present_result = surface.present();
        
        if self.frame_count < 5 {
            log::info!("Frame {}: size={}x{}, draw={}, present={}", 
                self.frame_count, width, height, draw_result, present_result);
        }

        // Log FPS every second
        if self.frame_count.is_multiple_of(60) {
            let fps = self.frame_count as f32 / elapsed;
            log::info!("FPS: {:.1}", fps);
        }
    }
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
