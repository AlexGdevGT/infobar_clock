use std::sync::Arc;

use openaction::*;
use serde::{Deserialize, Serialize};

use lyt01::generate_clock_image;
use lyt01::convert_style_to_theme;
use tokio::sync::watch;
use crate::utils::FormatoHora;

use crate::lyt01;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Lyt01OrbiOutlineSettings {
    pub formato_hora: FormatoHora,
    pub estilo: String,
}

pub struct Lyt01OrbiOutlineAction {
    formato_tx: Arc<watch::Sender<FormatoHora>>,
    estilo_tx: Arc<watch::Sender<i8>>,
}

impl Lyt01OrbiOutlineAction {
    pub fn new() -> Self {
        let (tx, _) = watch::channel(FormatoHora::default());
        let (txs, _) = watch::channel(lyt01::THEME_GREEN);
        Self {
            formato_tx: Arc::new(tx),
            estilo_tx: Arc::new(txs),
        }
        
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
        log::info!("lyt01_orbi_outline started");

        let tema:i8 = convert_style_to_theme(&_settings.estilo);
        //let tema:i8 = match _settings.estilo.as_str() {
        //    "green" => lyt01::THEME_GREEN,
        //    "red" => lyt01::THEME_RED,
        //    "white" => lyt01::THEME_WHITE,
        //    "black" => lyt01::THEME_BLACK,
        //    _ => lyt01::THEME_GREEN, // default to green
        //};
        log::info!(">>> Tema seleccionado: {}", tema);

        // Inicializar con el formato guardado
        let _ = self.formato_tx.send(_settings.formato_hora.clone());
        // Crear un receiver para este loop
        let mut formato_rx = self.formato_tx.subscribe();
        let _estilo_inicial = self.estilo_tx.send(tema.clone());
        let mut estilo_rx = self.estilo_tx.subscribe();

        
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
                        log::info!("Formato cambiado, actualizando imagen...");
                        // continúa el loop inmediatamente
                    }
                    _ = estilo_rx.changed() => {
                        log::info!("Estilo cambiado, actualizando imagen...");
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
        let send_result = self.formato_tx.send(new_settings.formato_hora.clone());
        log::info!(">>> watch send result: {:?}", send_result);

        let tema:i8 = convert_style_to_theme(&new_settings.estilo);
        //let tema:i8 = match new_settings.estilo.as_str() {
        //    "green" => lyt01::THEME_GREEN,
        //    "red" => lyt01::THEME_RED,
        //    "white" => lyt01::THEME_WHITE,
        //    "black" => lyt01::THEME_BLACK,
        //    _ => lyt01::THEME_GREEN, // default to green
        //};
        let send_result = self.estilo_tx.send(tema.clone());
        log::info!(">>> watch send result: {:?}", send_result);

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