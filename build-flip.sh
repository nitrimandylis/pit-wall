#!/bin/sh
# Build Pit Wall for the Miyoo Flip (spruceOS) and lay it out as a Ports entry in dist/.
# If the SD card is mounted, it is also copied onto the card.
# Needs: rustup with the aarch64-unknown-linux-gnu target, zig, cargo-zigbuild.
set -e
cd "$(dirname "$0")"

CARD_MIRROR="$HOME/.miyoo-flip/card"
CARD="/Volumes/SPRUCE"
TARGET="aarch64-unknown-linux-gnu"
GLIBC="2.28" # oldest glibc the binary may ask for; the Flip's own SDL2 needs 2.27

# Homebrew's Rust cannot cross-compile, so use rustup's cargo for this build.
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"

# Link against the same SDL2 the Flip ships. The linker looks for the name libSDL2.so.
mkdir -p flip/lib
cp "$CARD_MIRROR/spruce/flip/lib/libSDL2-2.0.so" flip/lib/libSDL2.so

cargo zigbuild --release --target "$TARGET.$GLIBC"

rm -rf dist
mkdir -p dist/pitwall
cp "target/$TARGET/release/pit-wall" dist/pitwall/pitwall
cp "flip/Pit Wall.sh" dist/

if [ -d "$CARD/Roms/ports" ]; then
    # -X leaves out Mac-only file attributes, which FAT32 would store as "._" clutter.
    cp -RX dist/pitwall "dist/Pit Wall.sh" "$CARD/Roms/ports/"
    echo "Copied to $CARD/Roms/ports"
else
    echo "Card not mounted. Files are in dist/, copy both into Roms/ports on the card."
fi
