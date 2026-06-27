# Infobar Clock

A collections of clocks for the infobar in Stream Deck Neo.  
This plugin works with [OpenDeck](https://github.com/nekename/OpenDeck) software, from version 2.13.0, previous versions does not support infobar.   
This clocks are inpired by the first version of evilbug [evilbug:ft/neo-infobar](https://github.com/evilbug/OpenDeck/tree/ft/neo-infobar) also some styles inspired from elgato software.

## Clocks Layouts

- Simple  
![simple](screenshoots/simple.png)
- Orbi Outline  
![black](screenshoots/orbiout_black.png)  ![green](screenshoots/orbiout_green.png)  ![red](screenshoots/orbiout_red.png)  ![white](screenshoots/orbiout_white.png)
- Landscapes  
![autumn](screenshoots/landscape_autumn.png)  ![beach](screenshoots/landscape_beach.png)  ![nigh](screenshoots/landscape_night.png)  ![nat1](screenshoots/landscape_nature1.png)  ![nat2](screenshoots/landscape_nature2.png)
- Plex Mono  
![black](screenshoots/plexmono_black.png)  ![yellow](screenshoots/plexmono_yellow.png)  ![white](screenshoots/plexmono_white.png)
- Vintage  
![blue](screenshoots/vintage_blue.png)  ![bown](screenshoots/vintage_brown.png)  ![green](screenshoots/vintage_green.png)  ![white](screenshoots/vintage_white.png)  
- Coding  
![dark](screenshoots/coding_dark.png)  ![solarized](screenshoots/coding_solarized.png)  ![light](screenshoots/coding_light.png)

## Installation

Install via OpenDeck pluging manager or download lastest release and install manually in your plugins directory  
> [!NOTE]
> This plugin was designed and tested in linux only.

From source code: run the command to build de plugin
```shell
cargo build --release
```
Then run the script to install
```shell
./install.sh
```
or in one line
```shell
cargo build --release && ./install.sh
```

> [!NOTE]
> The script install the plugin for a native opendeck install, for opendeck flatpak install change the path

## Usage

Just drag and drop any item of the plugin in the infobar component then click it for set date format, style and other options in the property inspector.


