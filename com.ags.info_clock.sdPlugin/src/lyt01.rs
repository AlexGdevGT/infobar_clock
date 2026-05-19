use image::{Rgba, RgbaImage};
use imageproc::{drawing::{draw_hollow_rect_mut, draw_text_mut}, rect::Rect};
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local};

use crate::utils::draw_text_with_outline;
use crate::utils::FormatoHora;


pub const THEME_RED: i8 = 11;
pub const THEME_GREEN: i8 = 12;
pub const THEME_WHITE: i8 = 13;
pub const THEME_BLACK: i8 = 14;

pub fn generate_clock_image(tema: i8,formato: &FormatoHora) -> Result<String, String> {
    let mut image = RgbaImage::new(248, 58);
    let mut fondo = Rgba([255, 255, 255, 255]);
    let mut text_color = Rgba([251, 219, 0, 255]);
    if tema==THEME_RED {
        fondo = Rgba([255, 60, 78, 255]);
        text_color = Rgba([0, 0, 0, 255]);
    } else if tema==THEME_GREEN {
        fondo = Rgba([0, 0, 0, 255]);
        text_color = Rgba([1, 255, 42, 255]);
    } else if tema==THEME_WHITE {
        fondo = Rgba([255, 255, 255, 255]);
        text_color = Rgba([0, 0, 0, 255]);
    } else if tema==THEME_BLACK {
        fondo = Rgba([0, 0, 0, 255]);
        text_color = Rgba([255, 255, 255, 255]);
    }
    // Fill background
    for pixel in image.pixels_mut() {
        *pixel = fondo;
    }
    
    // Load font
    let font_data0 = include_bytes!("../assets/fonts/Orbitron-Regular.ttf");
    let font0 = FontRef::try_from_slice(font_data0).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();
    
    //let time_str = now.format("%I:%M").to_string();
    //let ampm_str: String = now.format("%p").to_string();
    // Formatear hora según el setting recibido desde pi.html
    let (time_str, ampm_str) = match formato {
        FormatoHora::AmPm => {
            let hour12 = now.format("%I:%M").to_string();
            let ampm = now.format("%p").to_string();
            (hour12, Some(ampm))
        }
        FormatoHora::Veinticuatro => {
            (now.format("%H:%M").to_string(), None)
        }
    };

    // Draw time 
    let time_scale = PxScale::from(44_f32 * 1.333_f32);
    draw_text_with_outline(&mut image, &time_str, 20, 0, time_scale, &font0, fondo, text_color, 2);

    let ampm_scale = PxScale::from(15_f32 * 1.333_f32);
    let ampm_text = ampm_str.as_deref().unwrap_or("");
    draw_text_mut(&mut image, text_color, 200, 18, ampm_scale, &font0, ampm_text);

    let rect = Rect::at(230, 10).of_size(4, 4);
    draw_hollow_rect_mut(&mut image, rect, text_color);
    let rect = Rect::at(230, 45).of_size(4, 4);
    draw_hollow_rect_mut(&mut image, rect, text_color);
    let rect = Rect::at(202, 45).of_size(4, 4);
    draw_hollow_rect_mut(&mut image, rect, text_color);

    // Encode to PNG
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png).map_err(|e| e.to_string())?;

    // Base64 encode
    let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
    Ok(format!("data:image/png;base64,{}", b64))
}

pub fn convert_style_to_theme(estilo: &str) -> i8 {
    match estilo {
        "green" => THEME_GREEN,
        "red" => THEME_RED,
        "white" => THEME_WHITE,
        "black" => THEME_BLACK,
        _ => THEME_GREEN, // default to green
    }
}
