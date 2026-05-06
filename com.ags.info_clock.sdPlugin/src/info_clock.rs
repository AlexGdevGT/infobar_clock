use openaction::*;
use serde::{Deserialize, Serialize};
use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Datelike, Local};

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct InfoClockSettings {
    // Add settings fields here if needed
}

pub struct InfoClockAction;

fn generate_clock_image() -> Result<String, String> {
    let mut image = RgbaImage::new(248, 58);

    // Fill background with black
    for pixel in image.pixels_mut() {
        *pixel = Rgba([0, 0, 0, 255]);
    }

    // Load font
    //let font_data = include_bytes!("../assets/fonts/Roboto-Regular.ttf");
    let font_data = include_bytes!("../assets/fonts/RobotoCondensed-Bold.ttf");
    let font = FontRef::try_from_slice(font_data).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();
    
    let time_str = now.format("%H:%M").to_string();
    //let day_str = now.format("%A").to_string().to_uppercase();
    //let day_str = now.format("%A").to_string().to_lowercase();
    let day_str = match now.weekday() {
        chrono::Weekday::Mon => "lunes",
        chrono::Weekday::Tue => "martes",
        chrono::Weekday::Wed => "miércoles",
        chrono::Weekday::Thu => "jueves",
        chrono::Weekday::Fri => "viernes",
        chrono::Weekday::Sat => "sábado",
        chrono::Weekday::Sun => "domingo",
    };
    let date_str = now.format("%m/%d/%Y").to_string();

    let text_color = Rgba([255, 255, 255, 255]);

    // Draw time (left side, vertically centered, larger font)
    let time_scale = PxScale::from(37_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 39, 2, time_scale, &font, &time_str);

    // Draw day of week (right side, below date)
    let day_scale = PxScale::from(16_f32 * 1.333);
    let text_color_day = Rgba([246, 211, 35, 255]);
    // Safely take up to 6 characters (avoids UTF-8 byte boundary panics)
    draw_text_mut(&mut image, text_color_day, 145, 6, day_scale, &font, &day_str);

    // Draw date (right side, top)
    let date_scale = PxScale::from(16_f32 * 1.333);
    draw_text_mut(&mut image, text_color, 145, 23, date_scale, &font, &date_str);

    // Encode to PNG
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png).map_err(|e| e.to_string())?;

    // Base64 encode
    let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
    Ok(format!("data:image/png;base64,{}", b64))
}

#[async_trait]
impl Action for InfoClockAction {
    const UUID: ActionUuid = "com.ags.info_clock.clock1";
    type Settings = InfoClockSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("info_clock started");
        
        let instance_id = instance.instance_id.clone();
        
        tokio::spawn(async move {
            loop {
                match generate_clock_image() {
                    Ok(b64_image) => {
                        if let Some(inst) = openaction::get_instance(instance_id.clone()).await {
                            if let Err(e) = inst.set_image(Some(b64_image), None).await {
                                log::error!("Failed to set clock image: {}", e);
                            }
                        } else {
                            // Instance is no longer available, stop the loop
                            break;
                        }
                    }
                    Err(e) => log::error!("Failed to generate clock image: {}", e),
                }
                
                tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            }
        });
        
        Ok(())
    }

    async fn key_down(
        &self,
        _instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        // Buttons not used on infobar
        Ok(())
    }
}