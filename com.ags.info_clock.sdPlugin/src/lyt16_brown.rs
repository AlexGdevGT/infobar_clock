use openaction::*;
use serde::{Deserialize, Serialize};

use lyt16::generate_clock_image;

use crate::lyt16;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Lyt16BrownSettings {
    // Add settings fields here if needed
}

pub struct Lyt16BrownAction;


#[async_trait]
impl Action for Lyt16BrownAction {
    const UUID: ActionUuid = "com.ags.info_clock.lyt16_brown";
    type Settings = Lyt16BrownSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("lyt16_brown started");
        
        let instance_id = instance.instance_id.clone();
        
        tokio::spawn(async move {
            loop {
                match generate_clock_image(lyt16::THEME_BROWN) {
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