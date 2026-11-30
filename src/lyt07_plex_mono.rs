use openaction::*;
use serde::{Deserialize, Serialize};
use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local};
use std::sync::Arc;

use tokio::sync::{broadcast, watch};
use crate::utils::FormatoHora;
use crate::utils::get_dayname;

const THEME_YELLOW: i8 = 71;
const THEME_BLACK: i8 = 72;
const THEME_WHITE: i8 = 73;


#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Lyt07PlexMonoSettings {
    pub formato_hora: FormatoHora,
    pub estilo: String,
    pub formato_fecha: String,
    pub language: String,
}

pub struct Lyt07PlexMonoAction {
	formato_tx: Arc<watch::Sender<FormatoHora>>,
    estilo_tx: Arc<watch::Sender<i8>>,
    formato_fecha_tx: Arc<watch::Sender<String>>,
	language_tx: Arc<watch::Sender<String>>,
    shutdown_tx: Arc<broadcast::Sender<()>>,
}

fn generate_clock_image(tema: i8,formato: &FormatoHora, formato_fecha: &str, language: &str) -> Result<String, String> {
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
    let day_str = get_dayname(language);
    let date_str = match formato_fecha {
        "dfddmmyyyy" => now.format("%d/%m/%Y").to_string(),
        "dfmmddyyyy" => now.format("%m/%d/%Y").to_string(),
        "dfyyyymmdd" => now.format("%Y/%m/%d").to_string(),
        _ => now.format("%d/%m/%Y").to_string(),
    };

    // Draw time 
    let time_scale = PxScale::from(34_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 108, 1, time_scale, &font1, &time_str);

    let ampm_scale = PxScale::from(16_f32 * 1.333_f32);
	let ampm_text = ampm_str.as_deref().unwrap_or("");
    draw_text_mut(&mut image, accent_color, 216, 13, ampm_scale, &font0, &ampm_text);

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

fn convert_style_to_theme(estilo: &str) -> i8 {
    match estilo {
        "yellow" => THEME_YELLOW,
        "black" => THEME_BLACK,
        "white" => THEME_WHITE,
        _ => THEME_BLACK, // default to night
    }
}

impl Lyt07PlexMonoAction {
    pub fn new() -> Self {
        let (tx, _) = watch::channel(FormatoHora::default());
        let (txs, _) = watch::channel(THEME_BLACK);
        let (txff, _) = watch::channel::<String>("dfddmmyyyy".into());
        let (txl, _) = watch::channel::<String>("es".into());
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            formato_tx: Arc::new(tx),
            estilo_tx: Arc::new(txs),
            formato_fecha_tx: Arc::new(txff),
            language_tx: Arc::new(txl),
            shutdown_tx: Arc::new(shutdown_tx),
        }
    }
}

#[async_trait]
impl Action for Lyt07PlexMonoAction {
    const UUID: ActionUuid = "com.ags.info_clock.lyt07_plex_mono";
    type Settings = Lyt07PlexMonoSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("lyt07_plex_mono started");
		let tema:i8 = convert_style_to_theme(&_settings.estilo);
		// Crear un receiver para este loop
        let mut formato_rx = self.formato_tx.subscribe();
        // Inicializar con el formato guardado
        let _ = self.formato_tx.send(_settings.formato_hora.clone());
        let mut estilo_rx = self.estilo_tx.subscribe();
        let _estilo_inicial = self.estilo_tx.send(tema.clone());
        let mut formato_fecha_rx = self.formato_fecha_tx.subscribe();
        let _ = self.formato_fecha_tx.send(_settings.formato_fecha.clone());
        let mut language_rx = self.language_tx.subscribe();
        let _language_inicial = self.language_tx.send(_settings.language.clone());
        let mut shutdown_rx = self.shutdown_tx.subscribe();
        
        let instance_id = instance.instance_id.clone();
        tokio::spawn(async move {
            loop {
				let formato = formato_rx.borrow().clone();
                let tema_actual = estilo_rx.borrow().clone();
                let formato_fecha_actual = formato_fecha_rx.borrow().clone();
                let language_actual = language_rx.borrow().clone();
                match generate_clock_image(tema_actual, &formato, &formato_fecha_actual, &language_actual) {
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
                    _ = formato_rx.changed() => {
                        //log::info!("Formato cambiado, actualizando imagen...");
                        // continúa el loop inmediatamente
                    }
                    _ = estilo_rx.changed() => {
                        //log::info!("Estilo cambiado, actualizando imagen...");
                        // continúa el loop inmediatamente
                    }
                    _ = formato_fecha_rx.changed() => {
                        //log::info!("Formato de fecha cambiado, actualizando imagen...");
                        // continúa el loop inmediatamente
                    }
                    _ = language_rx.changed() => {
                        //log::info!("Idioma cambiado, actualizando imagen...");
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

    async fn will_disappear(
        &self,
        _instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        let _ = self.shutdown_tx.send(());
        Ok(())
    }

	async fn send_to_plugin(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
        payload: &serde_json::Value,
    ) -> OpenActionResult<()> {
        log::info!(">>> send_to_plugin recibido: {:?}", payload);
        
        // Clonar los settings que ya vienen como parámetro
        let mut new_settings = _settings.clone();

        if let Some(fmt) = payload.get("formato_hora").and_then(|v| v.as_str()) {
            new_settings.formato_hora = match fmt {
                "ampm" => FormatoHora::AmPm,
                _ => FormatoHora::Veinticuatro,
            };
            log::info!(">>> formato parseado: {}", fmt);
        }

        if let Some(estilo) = payload.get("estilo").and_then(|v| v.as_str()) {
            new_settings.estilo = estilo.to_string();
            log::info!(">>> estilo parseado: {}", estilo);
        }

        if let Some(fmhr) = payload.get("formato_fecha").and_then(|v| v.as_str()) {
            new_settings.formato_fecha = fmhr.to_string();
            //log::info!(">>> formato de fecha parseado: {}", fmhr);
        }
        if let Some(language) = payload.get("language").and_then(|v| v.as_str()) {
            new_settings.language = language.to_string();
            //log::info!(">>> idioma parseado: {}", language);
        }

        // Notifica al loop inmediatamente
        let _send_result = self.formato_tx.send(new_settings.formato_hora.clone());
        //log::info!(">>> watch send result: {:?}", send_result);

        let tema:i8 = convert_style_to_theme(&new_settings.estilo);
        let _send_result = self.estilo_tx.send(tema.clone());
        //log::info!(">>> watch send result: {:?}", send_result);

        let _send_result = self.formato_fecha_tx.send(new_settings.formato_fecha.clone());
        //log::info!(">>> watch send result: {:?}", send_result);

        let _send_result = self.language_tx.send(new_settings.language.clone());
        //log::info!(">>> watch send result: {:?}", send_result);

        // Persistir los settings actualizados para que el loop los lea
        instance.set_settings(&new_settings).await?;

        log::info!(
            "Settings actualizados: formato='{}'",
            if new_settings.formato_hora == FormatoHora::AmPm { "ampm" } else { "24h" }
        );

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