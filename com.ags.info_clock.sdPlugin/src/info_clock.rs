use openaction::*;
use serde::{Deserialize, Serialize};
use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local};
use std::sync::Arc;
use tokio::sync::watch;

use crate::utils::get_dayname;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct InfoClockSettings {
    pub mi_texto: String,
    pub formato_hora: FormatoHora,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum FormatoHora {
    #[default]
    #[serde(rename = "24h")]
    Veinticuatro,
    #[serde(rename = "ampm")]
    AmPm,
}

pub struct InfoClockAction {
    formato_tx: Arc<watch::Sender<FormatoHora>>,
}

impl InfoClockAction {
    pub fn new() -> Self {
        let (tx, _) = watch::channel(FormatoHora::default());
        Self {
            formato_tx: Arc::new(tx),
        }
    }
}

fn generate_clock_image(formato: &FormatoHora) -> Result<String, String> {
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

    // Formatear hora según el setting recibido desde pi.html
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

    let day_str = get_dayname();
    let date_str = now.format("%d/%m/%Y").to_string();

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

        // Inicializar con el formato guardado
        let _ = self.formato_tx.send(_settings.formato_hora.clone());
        // Crear un receiver para este loop
        let mut formato_rx = self.formato_tx.subscribe();
        
        let instance_id = instance.instance_id.clone();

        tokio::spawn(async move {
            // Leer el formato actual desde los settings vivos del instance
            loop {
                let formato = formato_rx.borrow().clone();

                match generate_clock_image(&formato) {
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
                        log::info!("Formato cambiado, actualizando imagen...");
                        // continúa el loop inmediatamente
                    }
                    _ = tokio::time::sleep(std::time::Duration::from_secs(10)) => {
                        // continúa el loop por el tick normal
                        log::info!(">>> select! despertó por timeout");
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
        log::info!(">>> send_to_plugin recibido: {:?}", payload);
        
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
            log::info!(">>> formato parseado: {}", fmt);
        }

        // Notifica al loop inmediatamente
        let send_result = self.formato_tx.send(new_settings.formato_hora.clone());
        log::info!(">>> watch send result: {:?}", send_result);

        // Persistir los settings actualizados para que el loop los lea
        instance.set_settings(&new_settings).await?;

        log::info!(
            "Settings actualizados: texto='{}', formato='{}'",
            new_settings.mi_texto,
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
