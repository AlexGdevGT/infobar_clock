mod info_clock;
mod lyt16_blue;
mod lyt16;
mod lyt16_brown;
mod lyt16_green;
mod lyt16_white;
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
	register_action(info_clock::InfoClockAction).await;
	register_action(lyt16_blue::Lyt16BlueAction).await;
	register_action(lyt16_brown::Lyt16BrownAction).await;
	register_action(lyt16_green::Lyt16GreenAction).await;
	register_action(lyt16_white::Lyt16WhiteAction).await;

	run(std::env::args().collect()).await
}