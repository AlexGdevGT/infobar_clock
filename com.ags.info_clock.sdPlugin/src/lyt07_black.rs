use openaction::*;
use serde::{Deserialize, Serialize};

use lyt07::generate_clock_image;

use crate::lyt07;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Lyt07BlackSettings {
    // Add settings fields here if needed
}

pub struct Lyt07BlackAction;

#[async_trait]
impl Action for Lyt07BlackAction {
    const UUID: ActionUuid = "com.ags.info_clock.lyt07_black";
    type Settings = Lyt07BlackSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("lyt07_black started");
        let instance_id = instance.instance_id.clone();
        tokio::spawn(async move {
            loop {
                match generate_clock_image(lyt07::THEME_BLACK) {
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