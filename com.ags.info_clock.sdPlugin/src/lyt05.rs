use image::{Rgba};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local};

pub const THEME_NIGHT: i8 = 1;
pub const THEME_BEACH: i8 = 2;
pub const THEME_AUTUMN: i8 = 3;

pub fn generate_clock_image(tema: i8) -> Result<String, String> {
    let mut image;

    let text_color = Rgba([255, 255, 255, 255]);
    let mut img_name = "night_background.png";
    if tema==THEME_NIGHT {
        img_name = "night_background.png";
    } else if tema==THEME_BEACH {
        img_name = "beach_background.png";
    } else if tema==THEME_AUTUMN {
        img_name = "autumn_background.png";
    } 
    let img_path = format!("assets/images/{}",img_name);
    //log::info!("img: {}",img_path);

    image = image::open(img_path)
                .unwrap()
                .to_rgba8();
    
    // Load font
    let font_data = include_bytes!("../assets/fonts/VT323-Regular.ttf");
    let font = FontRef::try_from_slice(font_data).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();
    
    let time_str = now.format("%I:%M").to_string();
    let ampm_str: String = now.format("%p").to_string();

    // Draw time 
    let time_scale = PxScale::from(38_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 11, 1, time_scale, &font, &time_str);

    let ampm_scale = PxScale::from(25_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 120, 15, ampm_scale, &font, &ampm_str);

    // Encode to PNG
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png).map_err(|e| e.to_string())?;

    // Base64 encode
    let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
    Ok(format!("data:image/png;base64,{}", b64))
}

