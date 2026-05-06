use openaction::*;
use serde::{Deserialize, Serialize};
//use image::{Rgba, RgbaImage};
//use imageproc::drawing::draw_text_mut;
//use ab_glyph::{FontRef, PxScale};
//use std::io::Cursor;
//use base64::{Engine as _, engine::general_purpose};
//use chrono::{Local};

use lyt16::generate_clock_image;

use crate::lyt16;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Lyt16BlueSettings {
    // Add settings fields here if needed
}

pub struct Lyt16BlueAction;

/*fn generate_clock_image() -> Result<String, String> {
    let mut image = RgbaImage::new(232, 50);

    // Fill background
    for pixel in image.pixels_mut() {
        *pixel = Rgba([17, 34, 78, 255]);
    }

    // Load font
    let font_data = include_bytes!("../assets/fonts/FrederickatheGreat-Regular.ttf");
    let font = FontRef::try_from_slice(font_data).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();
    
    let time_str = now.format("%I:%M").to_string();
    let ampm_str: String = now.format("%p").to_string();

    let text_color = Rgba([184, 192, 255, 255]);

    // Draw time 
    let time_scale = PxScale::from(48_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 51, 0, time_scale, &font, &time_str);

    let ampm_scale = PxScale::from(20_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 176, 24, ampm_scale, &font, &ampm_str);

    // Encode to PNG
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png).map_err(|e| e.to_string())?;

    // Base64 encode
    let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
    Ok(format!("data:image/png;base64,{}", b64))
}*/

#[async_trait]
impl Action for Lyt16BlueAction {
    const UUID: ActionUuid = "com.ags.info_clock.lyt16_blue";
    type Settings = Lyt16BlueSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("lyt16_blue started");
        
        let instance_id = instance.instance_id.clone();
        
        tokio::spawn(async move {
            loop {
                match generate_clock_image(lyt16::THEME_BLUE) {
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