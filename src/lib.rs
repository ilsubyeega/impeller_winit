//! Impeller + Winit Hello World Library
//!
//! This crate provides integration between Flutter's Impeller renderer and winit.

pub mod impeller;
pub mod integration;

pub use impeller::{
    DisplayList, DisplayListBuilder, ImpellerBlurStyle, ImpellerColor, ImpellerDrawStyle,
    ImpellerFillType, ImpellerTileMode, Paint, Path, PathBuilder,
};


use impeller::ImpellerBlurStyle as BlurStyle;
use impeller::ImpellerColor as Color;
use impeller::ImpellerDrawStyle as DrawStyle;
use impeller::ImpellerFillType as FillType;
use impeller::ImpellerTileMode as TileMode;

/// Build an animated scene - exported for use in tests
pub fn build_animated_scene(time: f32, width: f32, height: f32) -> DisplayList {
    let mut builder = DisplayListBuilder::new();

    // Clear background with a gradient
    let bg_paint = {
        let mut paint = Paint::new();
        let colors = [
            Color::new(0.1, 0.1, 0.2, 1.0),
            Color::new(0.2, 0.1, 0.3, 1.0),
        ];
        let stops = [0.0, 1.0];
        paint.set_linear_gradient((0.0, 0.0), (width, height), &colors, &stops, TileMode::Clamp);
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
        paint.set_blur(BlurStyle::Normal, 5.0);

        builder.draw_circle(x, y, 30.0 + (time * 3.0).sin() * 10.0, &paint);
    }

    // Center pulsing circle
    {
        let pulse = (time * 2.0).sin() * 0.3 + 0.7;
        let mut paint = Paint::new();
        let colors = [
            Color::new(1.0, 0.3, 0.5, pulse),
            Color::new(0.3, 0.5, 1.0, pulse),
        ];
        let stops = [0.0, 1.0];
        paint.set_radial_gradient((cx, cy), 80.0, &colors, &stops, TileMode::Clamp);
        builder.draw_circle(cx, cy, 80.0, &paint);
    }

    // Rotating star
    builder.with_save(|b| {
        b.translate(cx, cy);
        b.rotate(time * 45.0);
        b.translate(-cx, -cy);

        let star = impeller::star_path(cx, cy, 60.0, 25.0, 5);
        let mut paint = Paint::new();
        paint.set_color(Color::new(1.0, 0.9, 0.2, 1.0));
        b.draw_path(&star, &paint);

        // Star outline
        paint.set_draw_style(DrawStyle::Stroke);
        paint.set_stroke_width(2.0);
        paint.set_color(Color::new(1.0, 0.5, 0.0, 1.0));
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

        let wave_path = path_builder.build(FillType::NonZero);

        let mut paint = Paint::new();
        paint.set_draw_style(DrawStyle::Stroke);
        paint.set_stroke_width(3.0);
        paint.set_color(Color::new(0.5, 1.0, 0.8, 0.8));

        builder.draw_path(&wave_path, &paint);
    }

    // Frame counter background
    {
        let mut paint = Paint::new();
        paint.set_color(Color::new(0.0, 0.0, 0.0, 0.5));
        builder.draw_rounded_rect(10.0, 10.0, 120.0, 30.0, 5.0, &paint);

        paint.set_color(Color::white());
        builder.draw_rect(20.0, 20.0, 100.0, 10.0, &paint);
    }

    builder.build()
}

/// Convert HSV to RGB color
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color {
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

    Color::new(r + m, g + m, b + m, 1.0)
}
