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

const TAG: &str = "[InfoClock]";

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct InfoClockSettings {
    pub mi_texto: String,
    pub formato_hora: FormatoHora,
    pub formato_fecha: String,
    pub language: String,
}

pub struct InfoClockAction {
    formato_tx: Arc<watch::Sender<FormatoHora>>,
    formato_fecha_tx: Arc<watch::Sender<String>>,
	language_tx: Arc<watch::Sender<String>>,
    shutdown_tx: Arc<broadcast::Sender<()>>,
}

impl InfoClockAction {
    pub fn new() -> Self {
        let (tx, _) = watch::channel(FormatoHora::default());
        let (txff, _) = watch::channel::<String>("dfddmmyyyy".into());
        let (txl, _) = watch::channel::<String>("es".into());
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            formato_tx: Arc::new(tx),
            formato_fecha_tx: Arc::new(txff),
            language_tx: Arc::new(txl),
            shutdown_tx: Arc::new(shutdown_tx),
        }
    }
}

fn generate_clock_image(formato: &FormatoHora, formato_fecha: &str, language: &str) -> Result<String, String> {
    let mut image = RgbaImage::new(248, 58);

    // Fill background with black
    for pixel in image.pixels_mut() {
        *pixel = Rgba([0, 0, 0, 255]);
    }

    let font_data = include_bytes!("../assets/fonts/RobotoCondensed-Bold.ttf");
    let font = FontRef::try_from_slice(font_data).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();

    // Formatear hora según el setting recibido desde propertyInspector
    let (time_str, ampm_label) = match formato {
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

    let text_color = Rgba([255, 255, 255, 255]);

    // Draw time (left side, vertically centered, larger font)
    let time_scale = PxScale::from(37_f32 * 1.333_f32);
    draw_text_mut(&mut image, text_color, 39, 2, time_scale, &font, &time_str);

    // Si es AM/PM, dibujar la etiqueta AM o PM debajo de la hora
    if let Some(label) = ampm_label {
        let ampm_scale = PxScale::from(13_f32 * 1.333_f32);
        draw_text_mut(&mut image, text_color, 12, 18, ampm_scale, &font, &label);
    }

    // Draw day of week 
    let day_scale = PxScale::from(16_f32 * 1.333);
    let text_color_day = Rgba([246, 211, 35, 255]);
    draw_text_mut(&mut image, text_color_day, 145, 6, day_scale, &font, &day_str);

    // Draw date 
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
        log::info!("Formato inicial: {}", if _settings.formato_hora == FormatoHora::AmPm { "ampm" } else { "24h" });
        
        // Crear un receiver para este loop
        let mut formato_rx = self.formato_tx.subscribe();
        // Inicializar con el formato guardado
        let _ = self.formato_tx.send(_settings.formato_hora.clone());
        let mut formato_fecha_rx = self.formato_fecha_tx.subscribe();
        let _ = self.formato_fecha_tx.send(_settings.formato_fecha.clone());
        let mut language_rx = self.language_tx.subscribe();
        let _language_inicial = self.language_tx.send(_settings.language.clone());
        let mut shutdown_rx = self.shutdown_tx.subscribe();
        
        let instance_id = instance.instance_id.clone();

        tokio::spawn(async move {
            // Leer el formato actual desde los settings vivos del instance
            loop {
                let formato = formato_rx.borrow().clone();
                let formato_fecha_actual = formato_fecha_rx.borrow().clone();
                let language_actual = language_rx.borrow().clone();
                //log::info!("{} Generando grafica, formato : {}", TAG, if formato == FormatoHora::AmPm { "ampm" } else { "24h" });
                //log::info!("{} Formato de fecha actual: {}", TAG, formato_fecha_actual);
                //log::info!("{} Idioma actual: {}", TAG, language_actual);
                match generate_clock_image(&formato, &formato_fecha_actual, &language_actual) {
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
                        //log::info!("{} Formato cambiado, actualizando imagen...", TAG);
                        // continúa el loop inmediatamente
                    }
                    _ = formato_fecha_rx.changed() => {
                        //log::info!("{} Formato de fecha cambiado, actualizando imagen...", TAG);
                        // continúa el loop inmediatamente
                    }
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

        if let Some(texto) = payload.get("mi_texto").and_then(|v| v.as_str()) {
            new_settings.mi_texto = texto.to_string();
        }

        if let Some(fmt) = payload.get("formato_hora").and_then(|v| v.as_str()) {
            new_settings.formato_hora = match fmt {
                "ampm" => FormatoHora::AmPm,
                _ => FormatoHora::Veinticuatro,
            };
            //log::info!("{} formato parseado: {}", TAG, fmt);
        }

        if let Some(fmt) = payload.get("formato_fecha").and_then(|v| v.as_str()) {
            new_settings.formato_fecha = fmt.to_string();
            //log::info!(">>> formato de fecha parseado: {}", fmt);
        }
        if let Some(language) = payload.get("language").and_then(|v| v.as_str()) {
            new_settings.language = language.to_string();
            //log::info!(">>> idioma parseado: {}", language);
        }

        // Notifica al loop inmediatamente
        let _send_result = self.formato_tx.send(new_settings.formato_hora.clone());
        //log::info!("{} watch send result: {:?}", TAG, _send_result);

        let _send_result = self.formato_fecha_tx.send(new_settings.formato_fecha.clone());
        //log::info!(">>> watch send result: {:?}", send_result);

        let _send_result = self.language_tx.send(new_settings.language.clone());
        //log::info!(">>> watch send result: {:?}", send_result);

        // Persistir los settings actualizados para que el loop los lea
        instance.set_settings(&new_settings).await?;

        log::info!(
            "Settings actualizados: texto='{}', formato='{}', formato_fecha='{}', language='{}'",
            new_settings.mi_texto,
            if new_settings.formato_hora == FormatoHora::AmPm { "ampm" } else { "24h" },
            new_settings.formato_fecha,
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
