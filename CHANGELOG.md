# CHANGELOG

## [1.1.0] - 2026-12-15

### Added

- Countdown to Christmas, animated snow and three themes

## [1.0.10] - 2026-11-23

### Added

- Date format YYYY/MM/DD in simple and plex mono

## [1.0.9] - 2026-07-01

### Fixed

- Set default theme red to orbi outline layout
- Set default theme black to plex mono layout
- Problem with loop, when delete the clock layout the loop still alive, now is deleted in `will_disappear`

## [1.0.8] - 2026-06-12

### Added

- Weekdays in german, french, portuguese in file `translations.json`
- Date format in coding, simple, plex mono
- Weekday language in Simple, plex mono

### Changed

- Set to english UI in property inspector

### Fixed

- Some issues on retrieve and save settings


## [1.0.7] - 2026-05-26

### Fixed

- Fix retrieve settings and draw clocks, it was getting default setting not saved

### Changed

- Orbi Outline, now show AM/PM in a square

### Removed

- Some innecesary logging

## [1.0.6] - 2026-05-20

### Added

- Styles and themes, now configurable in the property inspector
- `landscapes.html` for Landscapes plugin option
- `plex_mono.html` for Plex Mono plugin option
- `simple.html` for Simple clock plugin option
- `vintage.html` for Vintage plugin option
- `nature1_background.png` for landscapes background plugin option
- `nature2_background.png` for landscapes background plugin option
- "Coding" clock

### Changed

- Rename file `pi.html` to `simple.html`, property inspector for "Simple" clock
- Updated `manifest.json` for all their components

### Removed

- All secundaries files like lyt01*.rs, lyt05*.rs, lyt07*.rs, lyt16*.rs that no had property inspector
- `lyt01_black.rs` now configurable with `lyt01_orbi_outline.rs` and property ispector `orbi_outline.html`
- `lyt01_red.rs` now configurable with `lyt01_orbi_outline.rs` and property ispector `orbi_outline.html`
- `lyt01_white.rs` now configurable with `lyt01_orbi_outline.rs` and property ispector `orbi_outline.html`
- `lyt01.rs` merge into `lyt01_orbi_outline.rs`
- `lyt05_autumn.rs` now configurable with `lyt05_landscapes.rs` and property ispector `landscapes.html`
- `lyt05_beach.rs` now configurable with `lyt05_landscapes.rs` and property ispector `landscapes.html`
- `lyt05_night.rs` now configurable with `lyt05_landscapes.rs` and property ispector `landscapes.html`
- `lyt05.rs` merge into `lyt05_landscapes.rs`
- `lyt07_black.rs` now configurable with `lyt07_plex_mono.rs` and property ispector `plex_mono.html`
- `lyt07_yellow.rs` now configurable with `lyt07_plex_mono.rs` and property ispector `plex_mono.html`
- `lyt07.rs` merge into `lyt07_plex_mono.rs`
- `lyt16_blue.rs` now configurable with `lyt16_vintage.rs` and property ispector `vintage.html`
- `lyt16_brown.rs` now configurable with `lyt16_vintage.rs` and property ispector `vintage.html`
- `lyt16_green.rs` now configurable with `lyt16_vintage.rs` and property ispector `vintage.html`
- `lyt16_white.rs` now configurable with `lyt16_vintage.rs` and property ispector `vintage.html`
- `lyt16.rs` merge into `lyt16_vintage.rs` 
- `orbiout_black.png` now a square color for selecting style
- `orbiout_red.png` now a square color for selecting style

## [1.0.5] - 2026-05-11

### Fixed

- Funcionality change date format, now refresh when format changed

## [1.0.4] - 2026-05-10

### Added

- Functionality of propertyInpector for `info_clock.rs`

## [1.0.3] - 2026-05-09

### Added

- Clocks with layout 1 like streamdeck software
- `utils.rs` for common functions

### Fixed

- Format date in `info_clock.rs`


## [1.0.2] - 2026-05-06

### Added

- Clocks with layout 5,7 like streamdeck software

## [1.0.1] - 2026-05-05

### Added

- Clocks with layout 16 like streamdeck software, themes blue, brown, green, white

### Changed

- Improve `lyt16.rs` with function for generate image for the layout