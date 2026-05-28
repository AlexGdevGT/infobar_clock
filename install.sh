#!/bin/bash
# This script is used to install the plugin for the first time, it will copy all the necessary files to the correct location.
echo "installing plugin..."
mkdir -p /home/$USER/.config/opendeck/plugins/com.ags.info_clock.sdPlugin/
cp -R assets /home/$USER/.config/opendeck/plugins/com.ags.info_clock.sdPlugin/
cp manifest.json /home/$USER/.config/opendeck/plugins/com.ags.info_clock.sdPlugin/
cp target/release/infobar_clock /home/$USER/.config/opendeck/plugins/com.ags.info_clock.sdPlugin/info_clock-x86_64-unknown-linux-gnu
echo "plugin installed, please restart opendeck"