use openaction::*;
use serde::{Deserialize, Serialize};
use image::{Rgba};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local};
use std::sync::Arc;

use tokio::sync::{broadcast, watch};
use crate::utils::FormatoHora;

const THEME_NIGHT: i8 = 51;
const THEME_BEACH: i8 = 52;
const THEME_AUTUMN: i8 = 53;
const THEME_NATURE1: i8 = 54;
const THEME_NATURE2: i8 = 55;


#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Lyt05LandscapesSettings {
	pub formato_hora: FormatoHora,
    pub estilo: String,
}

pub struct Lyt05LandscapesAction {
	formato_tx: Arc<watch::Sender<FormatoHora>>,
    estilo_tx: Arc<watch::Sender<i8>>,
    shutdown_tx: Arc<broadcast::Sender<()>>,
}

fn generate_clock_image(tema: i8,formato: &FormatoHora) -> Result<String, String> {
    let mut image;

    let text_color = Rgba([255, 255, 255, 255]);
    let mut img_name = "night_background.png";
    if tema==THEME_NIGHT {
        img_name = "night_background.png";
    } else if tema==THEME_BEACH {
        img_name = "beach_background.png";
    } else if tema==THEME_AUTUMN {
        img_name = "autumn_background.png";
    } else if tema==THEME_NATURE1 {
        img_name = "nature1_background.png";
    } else if tema==THEME_NATURE2 {
        img_name = "nature2_background.png";
    }
    let img_path = format!("assets/images/{}",img_name);

    image = image::open(img_path)
                .unwrap()
                .to_rgba8();
    
    // Load font
    let font_data = include_bytes!("../assets/fonts/VT323-Regular.ttf");
    let font = FontRef::try_from_slice(font_data).map_err(|e| e.to_string())?;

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

    // Draw time 
    let time_scale = PxScale::from(38_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 11, 1, time_scale, &font, &time_str);

    let ampm_scale = PxScale::from(25_f32 * 1.333_f32);
	let ampm_text = ampm_str.as_deref().unwrap_or("");
    draw_text_mut(&mut image, text_color, 120, 15, ampm_scale, &font, &ampm_text);

    // Encode to PNG
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png).map_err(|e| e.to_string())?;

    // Base64 encode
    let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
    Ok(format!("data:image/png;base64,{}", b64))
}

fn convert_style_to_theme(estilo: &str) -> i8 {
    match estilo {
        "night" => THEME_NIGHT,
        "beach" => THEME_BEACH,
        "autumn" => THEME_AUTUMN,
        "nature1" => THEME_NATURE1,
        "nature2" => THEME_NATURE2,
        _ => THEME_NIGHT, // default to night
    }
}

impl Lyt05LandscapesAction {
    pub fn new() -> Self {
        let (tx, _) = watch::channel(FormatoHora::default());
        let (txs, _) = watch::channel(THEME_NIGHT);
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            formato_tx: Arc::new(tx),
            estilo_tx: Arc::new(txs),
            shutdown_tx: Arc::new(shutdown_tx),
        }
    }
}


#[async_trait]
impl Action for Lyt05LandscapesAction {
    const UUID: ActionUuid = "com.ags.info_clock.lyt05_landscapes";
    type Settings = Lyt05LandscapesSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("lyt05_landscapes started");
        let tema:i8 = convert_style_to_theme(&_settings.estilo);
		// Crear un receiver para este loop
        let mut formato_rx = self.formato_tx.subscribe();
        // Inicializar con el formato guardado
        let _ = self.formato_tx.send(_settings.formato_hora.clone());
        let mut estilo_rx = self.estilo_tx.subscribe();
        let _estilo_inicial = self.estilo_tx.send(tema.clone());
        let mut shutdown_rx = self.shutdown_tx.subscribe();
        let instance_id = instance.instance_id.clone();
        
        tokio::spawn(async move {
            loop {
				let formato = formato_rx.borrow().clone();
                let tema_actual = estilo_rx.borrow().clone();
                match generate_clock_image(tema_actual, &formato) {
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

        // Notifica al loop inmediatamente
        let _send_result = self.formato_tx.send(new_settings.formato_hora.clone());
        //log::info!(">>> watch send result: {:?}", _send_result);

        let tema:i8 = convert_style_to_theme(&new_settings.estilo);
        let _send_result = self.estilo_tx.send(tema.clone());
        //log::info!(">>> watch send result: {:?}", _send_result);

        // Persistir los settings actualizados para que el loop los lea
        instance.set_settings(&new_settings).await?;

        log::info!(
            "Settings actualizados: formatoHora='{}', estilo='{}'",
            if new_settings.formato_hora == FormatoHora::AmPm { "ampm" } else { "24h" },
            new_settings.estilo,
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