use openaction::*;
use serde::{Deserialize, Serialize};

use lyt07::generate_clock_image;

use crate::lyt07;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Lyt07YellowSettings {
    // Add settings fields here if needed
}

pub struct Lyt07YellowAction;


#[async_trait]
impl Action for Lyt07YellowAction {
    const UUID: ActionUuid = "com.ags.info_clock.lyt07_yellow";
    type Settings = Lyt07YellowSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("lyt07_yellow started");
        
        let instance_id = instance.instance_id.clone();
        
        tokio::spawn(async move {
            loop {
                match generate_clock_image(lyt07::THEME_YELLOW) {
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