use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local};

use crate::utils::get_dayname;

pub const THEME_YELLOW: i8 = 51;
pub const THEME_BLACK: i8 = 52;
pub const THEME_WHITE: i8 = 53;

pub fn generate_clock_image(tema: i8) -> Result<String, String> {
    let mut image = RgbaImage::new(248, 58);
    let mut fondo = Rgba([255, 255, 255, 255]);
    let mut text_color = Rgba([251, 219, 0, 255]);
    let mut accent_color = Rgba([21, 21, 21, 255]);
    let mut subtext_color = Rgba([255, 255, 255, 255]);
    if tema==THEME_YELLOW {
        fondo = Rgba([251, 219, 0, 255]);
        text_color = Rgba([21, 21, 21, 255]);
        accent_color = Rgba([21, 21, 21, 255]);
        subtext_color = Rgba([95, 81, 0, 255]);
    } else if tema==THEME_BLACK {
        fondo = Rgba([30, 30, 30, 255]);
        text_color = Rgba([255, 255, 255, 255]);
        accent_color = Rgba([255, 60, 78, 255]);
        subtext_color = Rgba([208, 208, 208, 255]);
    } else if tema==THEME_WHITE {
        fondo = Rgba([255, 255, 255, 255]);
        text_color = Rgba([21, 21, 21, 255]);
        accent_color = Rgba([255, 60, 78, 255]);
        subtext_color = Rgba([137, 137, 137, 255]);
    } 
    // Fill background
    for pixel in image.pixels_mut() {
        *pixel = fondo;
    }
    
    // Load font
    let font_data0 = include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf");
    let font0 = FontRef::try_from_slice(font_data0).map_err(|e| e.to_string())?;
    let font_data1 = include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf");
    let font1 = FontRef::try_from_slice(font_data1).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();
    
    let time_str = now.format("%I:%M").to_string();
    let ampm_str: String = now.format("%p").to_string();
    /*let day_str = match now.weekday() {
        chrono::Weekday::Mon => "lunes",
        chrono::Weekday::Tue => "martes",
        chrono::Weekday::Wed => "miércoles",
        chrono::Weekday::Thu => "jueves",
        chrono::Weekday::Fri => "viernes",
        chrono::Weekday::Sat => "sábado",
        chrono::Weekday::Sun => "domingo",
    };*/
    let day_str = get_dayname();
    let date_str = now.format("%m/%d/%Y").to_string();

    // Draw time 
    let time_scale = PxScale::from(34_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 108, 1, time_scale, &font1, &time_str);

    let ampm_scale = PxScale::from(16_f32 * 1.333_f32);
    draw_text_mut(&mut image, accent_color, 216, 13, ampm_scale, &font0, &ampm_str);

    let day_scale = PxScale::from(15_f32 * 1.333_f32);
    draw_text_mut(&mut image, subtext_color, 10, 7, day_scale, &font0, &day_str);

    let date_scale = PxScale::from(15_f32 * 1.333_f32);
    draw_text_mut(&mut image, subtext_color, 10, 24, date_scale, &font0, &date_str);

    // Encode to PNG
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png).map_err(|e| e.to_string())?;

    // Base64 encode
    let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
    Ok(format!("data:image/png;base64,{}", b64))
}

