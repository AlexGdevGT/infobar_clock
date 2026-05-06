use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local};

pub const THEME_BLUE: i8 = 1;
pub const THEME_BROWN: i8 = 2;
pub const THEME_GREEN: i8 = 3;
pub const THEME_WHITE: i8 = 4;

pub fn generate_clock_image(tema: i8) -> Result<String, String> {
    let mut image = RgbaImage::new(232, 50);

    let mut fondo = Rgba([255, 255, 255, 255]);
    let mut text_color = Rgba([184, 192, 255, 255]);
    if tema==THEME_BLUE {
        fondo = Rgba([17, 34, 78, 255]);
        text_color = Rgba([184, 192, 255, 255]);
    } else if tema==THEME_BROWN {
        fondo = Rgba([71, 40, 11, 255]);
        text_color = Rgba([255, 255, 255, 255]);
    } else if tema==THEME_GREEN {
        fondo = Rgba([38, 54, 28, 255]);
        text_color = Rgba([255, 133, 133, 255]);
    } else if tema==THEME_WHITE {
        fondo = Rgba([255, 255, 255, 255]);
        text_color = Rgba([0, 0, 0, 255]);
    }

    // Fill background
    for pixel in image.pixels_mut() {
        *pixel = fondo;
    }

    // Load font
    let font_data = include_bytes!("../assets/fonts/FrederickatheGreat-Regular.ttf");
    let font = FontRef::try_from_slice(font_data).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();
    
    let time_str = now.format("%I:%M").to_string();
    let ampm_str: String = now.format("%p").to_string();

    // Draw time 
    let time_scale = PxScale::from(46_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 51, 0, time_scale, &font, &time_str);

    let ampm_scale = PxScale::from(20_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 176, 20, ampm_scale, &font, &ampm_str);

    // Encode to PNG
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png).map_err(|e| e.to_string())?;

    // Base64 encode
    let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
    Ok(format!("data:image/png;base64,{}", b64))
}

