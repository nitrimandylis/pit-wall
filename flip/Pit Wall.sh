#!/bin/sh
# Pit Wall launcher. spruceOS runs this file when the game is picked in Ports,
# and saves everything the game prints to Saves/spruce/port.log.

GAMEDIR=/mnt/SDCARD/Roms/ports/pitwall
cd "$GAMEDIR"

# Use the SDL2 in this folder, not the Flip's older built-in one.
export LD_LIBRARY_PATH="$GAMEDIR:$LD_LIBRARY_PATH"

# Always use spruce's Nintendo-layout button map, where "a" is the button printed A.
# The Ports "Controller Mode" setting (X360 on this card) would swap A/B and X/Y.
export SDL_GAMECONTROLLERCONFIG_FILE=/mnt/SDCARD/Emu/PORTS/gamecontrollerdb_nintendo.txt

./pitwall
