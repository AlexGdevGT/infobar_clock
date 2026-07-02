use image::{Rgba, RgbaImage};
use imageproc::{drawing::{draw_hollow_rect_mut}, rect::Rect};
use ab_glyph::{FontRef, PxScale};
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local};
use std::sync::Arc;

use openaction::*;
use serde::{Deserialize, Serialize};

use tokio::sync::{broadcast, watch};
use crate::utils::FormatoHora;
use crate::utils::draw_text_with_outline;

const THEME_RED: i8 = 11;
const THEME_GREEN: i8 = 12;
const THEME_WHITE: i8 = 13;
const THEME_BLACK: i8 = 14;

const TAG: &str = "[Lyt01OrbiOutline]";

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Lyt01OrbiOutlineSettings {
    pub formato_hora: FormatoHora,
    pub estilo: String,
}

pub struct Lyt01OrbiOutlineAction {
    formato_tx: Arc<watch::Sender<FormatoHora>>,
    estilo_tx: Arc<watch::Sender<i8>>,
    shutdown_tx: Arc<broadcast::Sender<()>>,
}

impl Lyt01OrbiOutlineAction {
    pub fn new() -> Self {
        let (tx, _) = watch::channel(FormatoHora::default());
        let (txs, _) = watch::channel(THEME_RED);
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            formato_tx: Arc::new(tx),
            estilo_tx: Arc::new(txs),
            shutdown_tx: Arc::new(shutdown_tx),
        }
    }
}

fn generate_clock_image(tema: i8,formato: &FormatoHora) -> Result<String, String> {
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

    let mut xtime = 20;
    let cant_unos = time_str.split(':').next().unwrap_or("").matches('1').count();
    if cant_unos == 1 {
        xtime = 30;
    } else if cant_unos >= 2 {
        xtime = 40;
    }
    // Draw time 
    let time_scale = PxScale::from(44_f32 * 1.333_f32);
    draw_text_with_outline(&mut image, &time_str, xtime, 0, time_scale, &font0, fondo, text_color, 2);

    match formato {
        FormatoHora::AmPm => {
            //let rect = Rect::at(196, 17).of_size(41, 24);
            //draw_filled_rect_mut(&mut image, rect, text_color);
            let ampm_scale = PxScale::from(19_f32 * 1.333_f32);
            let ampm_text = ampm_str
                    .as_deref()
                    .map(|s| s.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" "))
                    .unwrap_or("".to_string());
            //draw_text_mut(&mut image, fondo, 198, 18, ampm_scale, &font0, &ampm_text);
            draw_text_with_outline(&mut image, &ampm_text, 198, 18, ampm_scale, &font0, fondo, text_color, 2);
        }
        FormatoHora::Veinticuatro => {}
    } 
    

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

fn convert_style_to_theme(estilo: &str) -> i8 {
    match estilo {
        "green" => THEME_GREEN,
        "red" => THEME_RED,
        "white" => THEME_WHITE,
        "black" => THEME_BLACK,
        _ => THEME_RED, // default to red
    }
}

#[async_trait]
impl Action for Lyt01OrbiOutlineAction {
    const UUID: ActionUuid = "com.ags.info_clock.lyt01_orbi_outline";
    type Settings = Lyt01OrbiOutlineSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("-- lyt01_orbi_outline started --");

        let tema:i8 = convert_style_to_theme(&_settings.estilo.clone());
        log::info!("{} Tema seleccionado: {} {}, formato: {}", TAG, tema, _settings.estilo, if _settings.formato_hora == FormatoHora::AmPm { "ampm" } else { "24h" });

        // Crear un receiver para este loop
        let mut formato_rx = self.formato_tx.subscribe();
        // Inicializar con el formato guardado
        let _ = self.formato_tx.send(_settings.formato_hora.clone());
        let mut estilo_rx = self.estilo_tx.subscribe();
        let _ = self.estilo_tx.send(tema.clone());
        let mut shutdown_rx = self.shutdown_tx.subscribe();

        let instance_id = instance.instance_id.clone();
        
        tokio::spawn(async move {
            loop {
                let formato = formato_rx.borrow().clone();
                let tema_actual = estilo_rx.borrow().clone();
                //log::info!("{} Generando imagen con formato: {}, tema: {}", TAG, if formato == FormatoHora::AmPm { "ampm" } else { "24h" }, tema_actual);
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
                        //log::info!("{} Formato cambiado, actualizando imagen...", TAG);
                        // continúa el loop inmediatamente
                    }
                    _ = estilo_rx.changed() => {
                        //log::info!("{} Estilo cambiado, actualizando imagen...", TAG);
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
            //log::info!(">>> formato parseado: {}", fmt);
        }

        if let Some(estilo) = payload.get("estilo").and_then(|v| v.as_str()) {
            new_settings.estilo = estilo.to_string();
            //log::info!(">>> estilo parseado: {}", estilo);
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
            "{} Settings actualizados: formatoHora='{}', estilo='{}'",
            TAG,
            if new_settings.formato_hora == FormatoHora::AmPm { "ampm" } else { "24h" },
            new_settings.estilo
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
