use openaction::*;
use serde::{Deserialize, Serialize};
use image::{Rgba, RgbaImage, ImageEncoder, codecs::png::{PngEncoder, CompressionType, FilterType}};
use imageproc::drawing::draw_text_mut;
use imageproc::drawing::draw_filled_circle_mut;
use ab_glyph::{FontRef, PxScale};
use base64::{Engine as _, engine::general_purpose};
use chrono::{Local, Months, NaiveDate, NaiveDateTime, TimeZone};
use tokio::sync::{ watch};
use rand::{Rng, SeedableRng, rngs::StdRng};
use std::time::{Duration, Instant};
use std::collections::HashMap;
use std::sync::{Mutex, LazyLock};
use tokio::task::JoinHandle;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::utils::{tex_translations, medir_texto};

const TAG: &str = "[CDChristmas]";

const WIDTH: u32 = 248;
const HEIGHT: u32 = 58;
static REFRESH_SECS: AtomicU64 = AtomicU64::new(10);

static CHRISTMAS_DATE: LazyLock<Mutex<NaiveDateTime>> = LazyLock::new(|| {
    Mutex::new(
        NaiveDate::from_ymd_opt(2026, 12, 25)
            .and_then(|d| d.and_hms_opt(0,0, 0))
            .expect("invalid christmas date"),
    )
});

struct Copo {
    x_base: f32,   // posición horizontal central
    y: f32,
    velocidad: f32,
    radio: i32,
    fase: f32,     // desfase del balanceo
    amplitud: f32, // cuánto se balancea (px)
    frecuencia: f32,
}

struct Nieve {
    copos: Vec<Copo>,
    rng: StdRng,
    t: f32,
}

impl Nieve {
    fn new(cantidad: usize) -> Self {
        let mut rng = StdRng::from_entropy();
        let copos = (0..cantidad)
            .map(|_| Copo {
                x_base: rng.gen_range(0.0..WIDTH as f32),
                y: rng.gen_range(0.0..HEIGHT as f32),
                velocidad: rng.gen_range(0.8..2.0),
                radio: rng.gen_range(1..=2),
                fase: rng.gen_range(0.0..std::f32::consts::TAU),
                amplitud: rng.gen_range(2.0..5.0),
                frecuencia: rng.gen_range(0.6..1.4),
            })
            .collect();
        Self { copos, rng, t: 0.0 }
    }

    fn actualizar(&mut self, dt: f32) {
        self.t += dt;
        for c in &mut self.copos {
            c.y += c.velocidad * dt * 20.0; // velocidad en px por segundo

            if c.y > HEIGHT as f32 + 2.0 {
                c.y = -2.0;
                c.x_base = self.rng.gen_range(0.0..WIDTH as f32);
            }
        }
    }

    fn dibujar(&self, base: &RgbaImage) -> RgbaImage {
        let mut frame = base.clone();
        for c in &self.copos {
            let x = c.x_base + (self.t * c.frecuencia + c.fase).sin() * c.amplitud;
            let color = if c.radio == 2 {
                Rgba([255, 255, 255, 255])
            } else {
                Rgba([225, 230, 240, 255])
            };
            draw_filled_circle_mut(&mut frame, (x.round() as i32, c.y.round() as i32), c.radio, color);
        }
        frame
    }
}

#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
pub struct Config { language: String, theme: String }

struct Running {
    handle: JoinHandle<()>,
    config_tx: watch::Sender<Config>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct CDChristmasSettings {
    #[serde(flatten)]
    pub config: Config,
}

pub struct CDChristmasAction {
    running: Mutex<HashMap<String, Running>>,
}

impl CDChristmasAction {
    pub fn new() -> Self {
        Self { running: Mutex::new(HashMap::new()) }
    }
}

fn config_or_default(c: &Config) -> Config {
    Config {
        language: if c.language.is_empty() { "en".into() } else { c.language.clone() },
        theme: if c.theme.is_empty() { "red".into() } else { c.theme.clone() },
    }
}

fn render_base(language: &str, theme: &str) -> Result<RgbaImage, String> {
    let mut image = RgbaImage::new(WIDTH, HEIGHT);
    let christmas_date_dt = Local.from_local_datetime(&christmas_date()).single()
        .ok_or_else(|| "Could not resolve Christmas date in local timezone".to_string())?;
	let mut text_color = Rgba([248, 210, 106, 255]);
	let mut text_color_keys = Rgba([246, 211, 35, 255]);
    let mut fondo = Rgba([155, 40, 72, 255]);

    if theme == "red" {
        fondo = Rgba([155, 40, 72, 255]);
        text_color = Rgba([248, 210, 106, 255]);
        text_color_keys = Rgba([246, 211, 35, 255]);
    } else if theme == "green" {
        fondo = Rgba([33, 72, 60, 255]);
        text_color = Rgba([248, 210, 106, 255]);
        text_color_keys = Rgba([246, 211, 35, 255]);
    } else if theme == "blue" {
        fondo = Rgba([35, 64, 98, 255]);
        text_color = Rgba([255, 255, 255, 255]);
        text_color_keys = Rgba([255, 255, 255, 255]);
    }

    // Fill background
    for pixel in image.pixels_mut() {
        *pixel = fondo;
    }

    let font_data = include_bytes!("../assets/fonts/RobotoCondensed-Bold.ttf");
    let font = FontRef::try_from_slice(font_data).map_err(|e| e.to_string())?;
	let font_data2 = include_bytes!("../assets/fonts/rapunled.regular.ttf");
    let font2 = FontRef::try_from_slice(font_data2).map_err(|e| e.to_string())?;

    // Get current time and date
    let now = Local::now();
	let diff = christmas_date_dt - now;

	let time_scale = PxScale::from(28_f32 * 1.333_f32);
	let name_time_scale = PxScale::from(14_f32 * 1.333_f32);
    
	if diff.num_seconds() < 0 {
        if diff.num_days() < -5 {
            let christmas_date2 = christmas_date().checked_add_months(Months::new(12))
                .ok_or_else(|| "Invalid Christmas date".to_string())?;
            set_christmas_date(christmas_date2);
            set_refresh_secs(10);
        } else {
            let msg = tex_translations(language, "chrxmsg");
            let mut msg_scale = PxScale::from(24_f32 * 1.333_f32);
            let img_ancho = image.width() as f32;
            let mut texto_ancho = medir_texto(&font2, msg_scale, &msg);
            if texto_ancho > WIDTH as f32 {
                msg_scale = PxScale::from(20_f32 * 1.333_f32);
                texto_ancho = medir_texto(&font2, msg_scale, &msg);
            }
            let x_msg = ((img_ancho - texto_ancho) / 2.0) as i32;
            set_refresh_secs(60);
            draw_text_mut(&mut image, text_color, x_msg, 12, msg_scale, &font2, &msg);
        }
	} else if diff.num_seconds() < 60 {
        let seconds_str = format!("{:02}", diff.num_seconds());
        let msg_scale = PxScale::from(34_f32 * 1.333_f32);
        let img_ancho = image.width() as f32;
        let texto_ancho = medir_texto(&font2, msg_scale, &seconds_str);
        let x_msg = ((img_ancho - texto_ancho) / 2.0) as i32;
        set_refresh_secs(1);
		draw_text_mut(&mut image, text_color, x_msg, 7, msg_scale, &font2, &seconds_str);

    } else {
		let days    = diff.num_days();
    	let hours   = diff.num_hours() % 24;
    	let mins    = diff.num_minutes() % 60;
		
		let day_str = format!("{:02}", days);
		let hours_str = format!("{:02}", hours);
		let mins_str = format!("{:02}", mins);
		let key_days = tex_translations(language, "days");
		let key_hours = tex_translations(language, "hours");
		let key_mins = tex_translations(language, "minutes");

		// Draw time (left side, vertically centered, larger font)
        let x_days: i32 = if days > 99 { 12 } else { 35 };
		draw_text_mut(&mut image, text_color, x_days, 4, time_scale, &font2, &day_str);
		draw_text_mut(&mut image, text_color_keys, &x_days + 1, 36, name_time_scale, &font, &key_days);

		draw_text_mut(&mut image, text_color, 100, 4, time_scale, &font2, &hours_str);
		draw_text_mut(&mut image, text_color_keys, 101, 36, name_time_scale, &font, &key_hours);

		draw_text_mut(&mut image, text_color, 167, 4, time_scale, &font2, &mins_str);
		draw_text_mut(&mut image, text_color_keys, 169, 36, name_time_scale, &font, &key_mins);
	}

    Ok(image)
}

fn encode_png_b64(image: &RgbaImage) -> Result<String, String> {
    let mut buffer = Vec::new();
    // Compresión rápida: importa porque se codifica en cada frame
    PngEncoder::new_with_quality(&mut buffer, CompressionType::Fast, FilterType::NoFilter)
        .write_image(image.as_raw(), image.width(), image.height(), image::ExtendedColorType::Rgba8)
        .map_err(|e| e.to_string())?;

    let b64 = general_purpose::STANDARD.encode(buffer);
    Ok(format!("data:image/png;base64,{}", b64))
}

pub fn set_refresh_secs(secs: u64) {
    REFRESH_SECS.store(secs.max(1), Ordering::Relaxed); // mínimo 1 s
}

pub fn refresh_secs() -> u64 {
    REFRESH_SECS.load(Ordering::Relaxed)
}

pub fn christmas_date() -> NaiveDateTime {
    *CHRISTMAS_DATE.lock().unwrap() 
}

pub fn set_christmas_date(nueva: NaiveDateTime) {
    *CHRISTMAS_DATE.lock().unwrap() = nueva;
}

#[async_trait]
impl Action for CDChristmasAction {
    const UUID: ActionUuid = "com.ags.info_clock.cd_christmas";
    type Settings = CDChristmasSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        log::info!("cd_christmas started");

        let (config_tx, mut config_rx) = watch::channel(config_or_default(&_settings.config));
        let instance_id = instance.instance_id.clone();

        let handle = tokio::spawn(async move {
        let mut nieve = Nieve::new(35);
        let mut last_frame = Instant::now();
        let mut base: Option<RgbaImage> = None;
        let mut base_at = Instant::now();
        let mut needs_base = true;

        let mut ticker = tokio::time::interval(Duration::from_millis(150));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                res = config_rx.changed() => {
                    if res.is_err() { break; }
                    needs_base = true;
                }
                _ = ticker.tick() => {}
            }

            let ahora = Instant::now();
            let dt = ahora.duration_since(last_frame).as_secs_f32().min(0.5);
            last_frame = ahora;

            if needs_base || base_at.elapsed() >= Duration::from_secs(refresh_secs()) {
                let config = config_rx.borrow().clone();
                match render_base(&config.language, &config.theme) {
                    Ok(b) => { base = Some(b); base_at = Instant::now(); needs_base = false; }
                    Err(e) => { log::error!("{} render_base: {}", TAG, e); continue; }
                }
            }

            let Some(base_img) = base.as_ref() else { continue };

            nieve.actualizar(dt);
            let frame = nieve.dibujar(base_img);

            match encode_png_b64(&frame) {
                Ok(b64) => {
                    match openaction::get_instance(instance_id.clone()).await {
                        Some(inst) => {
                            if let Err(e) = inst.set_image(Some(b64), None).await {
                                log::error!("{} set_image: {}", TAG, e);
                            }
                        }
                        None => break,
                    }
                }
                Err(e) => log::error!("{} encode: {}", TAG, e),
            }
        }
    });

        // Si ya había un loop para esta instancia, se detiene antes de guardar el nuevo
        let mut running = self.running.lock().unwrap();
        if let Some(old) = running.insert(instance.instance_id.clone(), Running { handle, config_tx }) {
            old.handle.abort();
        }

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

        
        if let Some(language) = payload.get("language").and_then(|v| v.as_str()) {
            new_settings.config.language = language.to_string();
            //log::info!(">>> idioma parseado: {}", language);
        }

        if let Some(theme) = payload.get("theme").and_then(|v| v.as_str()) {
            new_settings.config.theme = theme.to_string();
            //log::info!(">>> tema parseado: {}", theme);
        }

        if let Some(r) = self.running.lock().unwrap().get(&instance.instance_id) {
            r.config_tx.send_replace(config_or_default(&new_settings.config));
        }

        // Persistir los settings actualizados para que el loop los lea
        instance.set_settings(&new_settings).await?;

        //log::info!(
        //    "Settings actualizados: language='{}', theme='{}'",
        //    new_settings.config.language, new_settings.config.theme
        //);

        Ok(())
    }

    async fn will_disappear(
        &self,
        _instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        if let Some(r) = self.running.lock().unwrap().remove(&_instance.instance_id) {
            r.handle.abort();
        }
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
