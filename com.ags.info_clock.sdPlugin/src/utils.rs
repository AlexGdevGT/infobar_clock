use chrono::{Datelike, Local};
use ab_glyph::{FontRef, PxScale};
use imageproc::drawing::draw_text_mut;
use image::{ImageBuffer, Rgba};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum FormatoHora {
    #[default]
    #[serde(rename = "24h")]
    Veinticuatro,
    #[serde(rename = "ampm")]
    AmPm,
}

/**
 * Obtiene el día de la semana en español
 */
pub fn get_dayname() -> &'static str {
    let now = Local::now();
    match now.weekday() {
        chrono::Weekday::Mon => "lunes",
        chrono::Weekday::Tue => "martes",
        chrono::Weekday::Wed => "miércoles",
        chrono::Weekday::Thu => "jueves",
        chrono::Weekday::Fri => "viernes",
        chrono::Weekday::Sat => "sábado",
        chrono::Weekday::Sun => "domingo",
    }
}

/**
 * Dibuja texto con outline en las letras
 */
pub fn draw_text_with_outline(
    img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    text: &str,
    x: i32,
    y: i32,
    scale: PxScale,
    font: &FontRef,
    text_color: Rgba<u8>,
    outline_color: Rgba<u8>,
    outline_width: i32,  // grosor del outline en píxeles
) {
    // Primero dibuja el outline (en todas las direcciones)
    for dx in -outline_width..=outline_width {
        for dy in -outline_width..=outline_width {
            if dx == 0 && dy == 0 { continue; } // skip el centro
            draw_text_mut(img, outline_color, x + dx, y + dy, scale, font, text);
        }
    }

    // Luego dibuja el texto principal encima
    draw_text_mut(img, text_color, x, y, scale, font, text);
}