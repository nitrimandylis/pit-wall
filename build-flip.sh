#!/bin/sh
# Build Pit Wall for the Miyoo Flip (spruceOS) and lay it out as a Ports entry in dist/.
# If the SD card is mounted, it is also copied onto the card.
# Needs: rustup with the aarch64-unknown-linux-gnu target, zig, cargo-zigbuild.
set -e
cd "$(dirname "$0")"

# A copy of a spruceOS SD card on this computer. Set CARD_MIRROR to use another folder.
CARD_MIRROR="${CARD_MIRROR:-$HOME/.miyoo-flip/card}"
# Where the SD card mounts. Set CARD to use another path.
CARD="${CARD:-/Volumes/SPRUCE}"
TARGET="aarch64-unknown-linux-gnu"
GLIBC="2.28" # oldest glibc the binary may ask for; the Flip's own SDL2 needs 2.27

# Homebrew's Rust cannot cross-compile, so use rustup's cargo for this build.
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"

# Link against the SDL2 that the spruce menu itself runs on (2.32). The linker looks for the name libSDL2.so.
mkdir -p flip/lib
cp "$CARD_MIRROR/spruce/flip/lib/libSDL2-2.0.so" flip/lib/libSDL2.so

cargo zigbuild --release --target "$TARGET.$GLIBC"

rm -rf dist
mkdir -p dist/pitwall
cp "target/$TARGET/release/pit-wall" dist/pitwall/pitwall
# Ship that SDL2 next to the game, under the name the binary asks for at run time.
# The Flip's built-in SDL2 is too old for the sdl2 crate (no SDL_HasWindowSurface).
cp flip/lib/libSDL2.so dist/pitwall/libSDL2-2.0.so.0
cp "flip/Pit Wall.sh" dist/
# Cover art for the Ports menu: a picture of the title screen (spruce converts it itself).
mkdir -p dist/Imgs
cp "flip/Pit Wall.png" dist/Imgs/

if [ -d "$CARD/Roms/ports" ]; then
    cp -R dist/pitwall "dist/Pit Wall.sh" "$CARD/Roms/ports/"
    cp "dist/Imgs/Pit Wall.png" "$CARD/Roms/ports/Imgs/"
    rm -f "$CARD/Roms/ports/Imgs/._Pit Wall.png"
    # macOS leaves "._" attribute files on FAT32 cards. Remove them.
    dot_clean -m "$CARD/Roms/ports/pitwall"
    rm -f "$CARD/Roms/ports/._Pit Wall.sh" "$CARD/Roms/ports/._pitwall"
    echo "Copied to $CARD/Roms/ports"
else
    echo "Card not mounted. Files are in dist/, copy its contents into Roms/ports on the card."
fi
