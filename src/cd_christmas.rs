use openaction::*;
use serde::{Deserialize, Serialize};
use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local, NaiveDate, TimeZone};
use std::sync::Arc;
use tokio::sync::{broadcast, watch};

use crate::utils::{FormatoHora, tex_translations};

const TAG: &str = "[CDChristmas]";

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct CDChristmasSettings {
    pub mi_texto: String,
    pub formato_hora: FormatoHora,
    pub formato_fecha: String,
    pub language: String,
}

pub struct CDChristmasAction {
	language_tx: Arc<watch::Sender<String>>,
    shutdown_tx: Arc<broadcast::Sender<()>>,
}

impl CDChristmasAction {
    pub fn new() -> Self {
        let (txl, _) = watch::channel::<String>("es".into());
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            language_tx: Arc::new(txl),
            shutdown_tx: Arc::new(shutdown_tx),
        }
    }
}

fn generate_clock_image(language: &str) -> Result<String, String> {
    let mut image = RgbaImage::new(248, 58);
    let christmas_date = NaiveDate::from_ymd_opt(2026, 12, 25)
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .ok_or_else(|| "Invalid Christmas date".to_string())?;
    let christmas_date = Local.from_local_datetime(&christmas_date).single()
        .ok_or_else(|| "Could not resolve Christmas date in local timezone".to_string())?;
	let text_color = Rgba([248, 210, 106, 255]);
	let text_color_keys = Rgba([246, 211, 35, 255]);
	//let day_str = get_dayname(language);

    // Fill background
    for pixel in image.pixels_mut() {
        *pixel = Rgba([155, 40, 72, 255]);
    }

    let font_data = include_bytes!("../assets/fonts/RobotoCondensed-Bold.ttf");
    let font = FontRef::try_from_slice(font_data).map_err(|e| e.to_string())?;
	let font_data2 = include_bytes!("../assets/fonts/rapunled.regular.ttf");
    let font2 = FontRef::try_from_slice(font_data2).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();
	let diff = christmas_date - now;

	let time_scale = PxScale::from(28_f32 * 1.333_f32);
	let name_time_scale = PxScale::from(14_f32 * 1.333_f32);

	if diff.num_seconds() < 0 {
		draw_text_mut(&mut image, text_color, 1, 2, time_scale, &font, "Merry Christmas!");

	} else {
		let days    = diff.num_days();
    	let hours   = diff.num_hours() % 24;
    	let mins    = diff.num_minutes() % 60;
		
		let day_str = format!("{:02}", days);
		let hours_str = format!("{:02}", hours);
		let mins_str = format!("{:02}", mins);
		let key_days = tex_translations(language, "days");
		let key_hours = tex_translations(language, "hours");
		let key_mins = tex_translations(language, "minutes");

		// Draw time (left side, vertically centered, larger font)
		draw_text_mut(&mut image, text_color, 35, 4, time_scale, &font2, &day_str);
		draw_text_mut(&mut image, text_color_keys, 36, 36, name_time_scale, &font, &key_days);
		//draw_text_apilado(&mut image, text_color, 45, 2, PxScale::from(12_f32 * 1.333_f32), &font, &key_days);

		//draw_text_mut(&mut image, text_color, 83, 2, time_scale, &font2, &hours_str);
		//draw_text_mut(&mut image, text_color_keys, 125, 30, name_time_scale, &font, &key_hours);
		draw_text_mut(&mut image, text_color, 100, 4, time_scale, &font2, &hours_str);
		draw_text_mut(&mut image, text_color_keys, 101, 36, name_time_scale, &font, &key_hours);

		//draw_text_mut(&mut image, text_color, 163, 2, time_scale, &font2, &mins_str);
		//draw_text_mut(&mut image, text_color_keys, 205, 30, name_time_scale, &font, &key_mins);
		draw_text_mut(&mut image, text_color, 167, 4, time_scale, &font2, &mins_str);
		draw_text_mut(&mut image, text_color_keys, 169, 36, name_time_scale, &font, &key_mins);
	}


    // Encode to PNG
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png).map_err(|e| e.to_string())?;

    // Base64 encode
    let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
    Ok(format!("data:image/png;base64,{}", b64))
}

#[async_trait]
impl Action for CDChristmasAction {
    const UUID: ActionUuid = "com.ags.info_clock.cd_christmas";
    type Settings = CDChristmasSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("cd_christmas started");
        
        let mut language_rx = self.language_tx.subscribe();
        let _language_inicial = self.language_tx.send(_settings.language.clone());
        let mut shutdown_rx = self.shutdown_tx.subscribe();
        
        let instance_id = instance.instance_id.clone();

        tokio::spawn(async move {
            // Leer el formato actual desde los settings vivos del instance
            loop {
                let language_actual = language_rx.borrow().clone();
                //log::info!("{} Idioma actual: {}", TAG, language_actual);
                match generate_clock_image(&language_actual) {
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
                
                // Esperar lo que ocurra primero: cambio de formato O 10 segundos
                tokio::select! {
                    _ = language_rx.changed() => {
                        //log::info!("{} Idioma cambiado, actualizando imagen...", TAG);
                        // continúa el loop inmediatamente
                    }
                    _ = shutdown_rx.recv() => {
                        break;
                    }
                    _ = tokio::time::sleep(std::time::Duration::from_secs(10)) => {
                        // continúa el loop por el tick normal
                    }
                }
            }
        });

        Ok(())
    }

    // Recibe el mensaje enviado desde pi.html vía sendToPlugin
    async fn send_to_plugin(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
        payload: &serde_json::Value,
    ) -> OpenActionResult<()> {
        log::info!("{} send_to_plugin recibido: {:?}", TAG, payload);
        
        // Clonar los settings que ya vienen como parámetro
        let mut new_settings = _settings.clone();

        
        if let Some(language) = payload.get("language").and_then(|v| v.as_str()) {
            new_settings.language = language.to_string();
            //log::info!(">>> idioma parseado: {}", language);
        }

        // Notifica al loop inmediatamente
        let _send_result = self.language_tx.send(new_settings.language.clone());
        //log::info!(">>> watch send result: {:?}", send_result);

        // Persistir los settings actualizados para que el loop los lea
        instance.set_settings(&new_settings).await?;

        log::info!(
            "Settings actualizados: language='{}'",
            new_settings.language
        );

        Ok(())
    }

    async fn will_disappear(
        &self,
        _instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        let _ = self.shutdown_tx.send(());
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
