use chrono::{Datelike, Local};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use imageproc::drawing::draw_text_mut;
use image::{ImageBuffer, Rgba};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// Carga el JSON en tiempo de compilación
const TRANSLATIONS: &str = include_str!("../assets/translations.json");

#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum FormatoHora {
    #[default]
    #[serde(rename = "24h")]
    Veinticuatro,
    #[serde(rename = "ampm")]
    AmPm,
}


pub fn get_dayname(lang: &str) -> String {
    let translations: Value = serde_json::from_str(TRANSLATIONS)
        .expect("Error al parsear translations.json");

    // Obtener la clave del día actual
    let now = Local::now();
    let day_key = match now.weekday() {
        chrono::Weekday::Mon => "Mon",
        chrono::Weekday::Tue => "Tue",
        chrono::Weekday::Wed => "Wed",
        chrono::Weekday::Thu => "Thu",
        chrono::Weekday::Fri => "Fri",
        chrono::Weekday::Sat => "Sat",
        chrono::Weekday::Sun => "Sun",
    };

    // Buscar la traducción, si no existe el idioma cae a inglés
    translations[lang][day_key]
        .as_str()
        .unwrap_or_else(|| translations["en"][day_key].as_str().unwrap_or(day_key))
        .to_string()
}

pub fn tex_translations(lang: &str, key: &str) -> String {
    let translations: Value = serde_json::from_str(TRANSLATIONS)
        .expect("Error al parsear translations.json");

    translations[lang][key]
        .as_str()
        .or_else(|| translations["en"][key].as_str())
        .unwrap_or(key)
        .to_string()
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

/**
 * Mide el ancho del texto en píxeles usando la fuente y escala proporcionadas
 */
pub fn medir_texto(font: &FontRef, scale: PxScale, texto: &str) -> f32 {
    let scaled = font.as_scaled(scale);
    texto.chars().map(|c| scaled.h_advance(font.glyph_id(c))).sum()
}