# Infobar Clock

A collections of clocks for the infobar in Stream Deck Neo.  
This plugin works with [OpenDeck](https://github.com/nekename/OpenDeck) software, from version 2.13.0, previous versions does not support infobar. This plugin is compatible with Linux and Windows.   
The clocks are inspired by the first version of evilbug [evilbug:ft/neo-infobar](https://github.com/evilbug/OpenDeck/tree/ft/neo-infobar) also some styles inspired from elgato software.

## Clocks Layouts

- **Simple**  
  ![simple](screenshoots/simple.png)
- **Orbi Outline**  
  ![black](screenshoots/orbiout_black.png)  ![green](screenshoots/orbiout_green.png)  ![red](screenshoots/orbiout_red.png)  ![white](screenshoots/orbiout_white.png)
- **Landscapes**  
  ![autumn](screenshoots/landscape_autumn.png)  ![beach](screenshoots/landscape_beach.png)  ![nigh](screenshoots/landscape_night.png)  ![nat1](screenshoots/landscape_nature1.png)  ![nat2](screenshoots/landscape_nature2.png)
- **Plex Mono**  
  ![black](screenshoots/plexmono_black.png)  ![yellow](screenshoots/plexmono_yellow.png)  ![white](screenshoots/plexmono_white.png)
- **Vintage**  
  ![blue](screenshoots/vintage_blue.png)  ![bown](screenshoots/vintage_brown.png)  ![green](screenshoots/vintage_green.png)  ![white](screenshoots/vintage_white.png)  
- **Coding**  
  ![dark](screenshoots/coding_dark.png)  ![solarized](screenshoots/coding_solarized.png)  ![light](screenshoots/coding_light.png)
- **Countdown to Christmas**  
  It shows a countdown to christmas separted by days, hours and minutes, also shows an animated snow   
  ![cdchxred](screenshoots/cd_christmas_red.png)  ![cdchxgreen](screenshoots/cd_christmas_green.png)  ![cdchxblue](screenshoots/cd_christmas_blue.png)

## Installation

Install via OpenDeck pluging manager

### Manually

Download lastest release and install manually in your plugins directory   
Linux: commonly in `/home/$USER/.config/opendeck/plugins/` for flatpak installations, please find your path   
Windows: commonly in `C:\Users\<USER>\AppData\Roaming\opendeck\plugins`   

### From source code

Be sure to install the package `gcc-mingw-w64` for windows binary output   
and then  

```shell
rustup target add x86_64-pc-windows-gnu
```

run the command to build de plugin

```shell
#for linux
cargo build --release
#for windows
cargo build --release --target x86_64-pc-windows-gnu
```

Then run the script to install (linux)

```shell
./install.sh
```

or in one line (linux)

```shell
cargo build --release && ./install.sh
```

> [!NOTE]
> The script for install the plugin, is for a native opendeck install, for opendeck flatpak install change the path

## Usage

Just drag and drop any item of the plugin into the infobar component then click it for set date format, style and other options in the property inspector.

## ❤️ Support This Project

If you find this project useful, consider sponsoring its development. Your support helps me dedicate more time to maintenance, improvements, and new features.  

Every contribution, no matter how small, is greatly appreciated. Thank you for supporting open source!  

☕ https://ko-fi.com/alexgdev 
