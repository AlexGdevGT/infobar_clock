mod info_clock;
mod utils;
mod lyt01_orbi_outline;
mod lyt05_landscapes;
mod lyt07_plex_mono;
mod lyt16_vintage;
mod coding;
mod cd_christmas;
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
	register_action(lyt05_landscapes::Lyt05LandscapesAction::new()).await;
	register_action(lyt01_orbi_outline::Lyt01OrbiOutlineAction::new()).await;
	register_action(lyt07_plex_mono::Lyt07PlexMonoAction::new()).await;
	register_action(lyt16_vintage::Lyt16VintageAction::new()).await;
	register_action(coding::CodingAction::new()).await;
	register_action(cd_christmas::CDChristmasAction::new()).await;
	run(std::env::args().collect()).await
}