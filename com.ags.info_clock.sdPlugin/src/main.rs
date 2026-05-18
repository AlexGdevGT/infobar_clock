mod info_clock;
mod lyt16_blue;
mod lyt16;
mod lyt16_brown;
mod lyt16_green;
mod lyt16_white;
mod lyt05;
mod lyt05_night;
mod lyt05_beach;
mod lyt05_autumn;
mod lyt07;
mod lyt07_yellow;
mod lyt07_black;
mod utils;
mod lyt01;
mod lyt01_red;
mod lyt01_black;
mod lyt01_white;
mod lyt01_orbi_outline;
use openaction::*;

struct GlobalEventHandler;
#[async_trait]
impl global_events::GlobalEventHandler for GlobalEventHandler {
	async fn device_did_connect(
		&self,
		_event: global_events::DeviceDidConnectEvent,
	) -> OpenActionResult<()> {
		 Ok(())
	}

	async fn device_did_disconnect(
		&self,
		_event: global_events::DeviceDidDisconnectEvent,
	) -> OpenActionResult<()> {
		 Ok(())
	}
}

#[tokio::main]
async fn main() -> OpenActionResult<()> {
	{
		use simplelog::*;
		if let Err(error) = TermLogger::init(
			LevelFilter::Debug,
			Config::default(),
			TerminalMode::Stdout,
			ColorChoice::Never,
		) {
			eprintln!("Logger initialization failed: {}", error);
		}
	}

	global_events::set_global_event_handler(&GlobalEventHandler);
	register_action(info_clock::InfoClockAction::new()).await;
	register_action(lyt16_blue::Lyt16BlueAction).await;
	register_action(lyt16_brown::Lyt16BrownAction).await;
	register_action(lyt16_green::Lyt16GreenAction).await;
	register_action(lyt16_white::Lyt16WhiteAction).await;
	register_action(lyt05_night::Lyt05NightAction).await;
	register_action(lyt05_beach::Lyt05BeachAction).await;
	register_action(lyt05_autumn::Lyt05AutumnAction).await;
	register_action(lyt07_yellow::Lyt07YellowAction).await;
	register_action(lyt07_black::Lyt07BlackAction).await;
	register_action(lyt01_red::Lyt01RedAction).await;
	register_action(lyt01_black::Lyt01BlackAction).await;
	register_action(lyt01_white::Lyt01WhiteAction).await;
	register_action(lyt01_orbi_outline::Lyt01OrbiOutlineAction::new()).await;
	run(std::env::args().collect()).await
}