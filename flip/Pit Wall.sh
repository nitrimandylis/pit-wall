#!/bin/sh
# Pit Wall launcher. spruceOS runs this file when the game is picked in Ports,
# and saves everything the game prints to Saves/spruce/port.log.

GAMEDIR=/mnt/SDCARD/Roms/ports/pitwall
cd "$GAMEDIR"

# The button map spruce prepares for ports ("a" is the button printed A).
export SDL_GAMECONTROLLERCONFIG_FILE=/mnt/SDCARD/Persistent/portmaster/PortMaster/gamecontrollerdb.txt

./pitwall
