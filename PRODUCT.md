# Pit Wall

What it is: an F1 strategy game where you are the strategist and only see the timing screen. Laps tick by live (2s each). You call the car in and choose soft, medium, hard or inter tyres. Races have rain with a radar warning, safety cars that make stops cheap, and rivals that cover undercuts and pick tyres by working out the fastest stint. Setup screen: race length, rival difficulty, starting tyre.

Code: `src/race.rs` is the whole simulation with no input or drawing. `src/main.rs` is the SDL2 front end, one program for the Mac (640x480 window, `cargo run`) and the Miyoo Flip. `src/font.rs` is a public-domain 8x8 pixel font drawn at 2x, which gives a 40x30 character grid. The terminal (crossterm) front end was retired; it is in git at commit 70f2bdb.

State: the full game runs on the SDL2 front end. The Flip smoke test passed on 2026-12-07 (screen upright at 640x480, buttons arrive through the controller map). `cargo test` also draws the race screen with no display and saves it to `target/race.bmp`.

Flip build: `./build-flip.sh` cross-compiles with cargo-zigbuild (aarch64, glibc 2.28), links dynamically against the SDL2 2.32 that the spruce menu runs on, ships a copy of it beside the game (the Flip's built-in SDL2 is too old for the sdl2 crate), and writes a Ports entry (`Pit Wall.sh` + `pitwall/`) to `dist/` and to the card if it is mounted. A static binary does not work: SDL2 must load the Flip's display driver at run time.

Flip v1 (built): same screen as the terminal version plus colour (tyre compounds, safety car, your row). Buttons: D-pad, A, B, Start as before; Select quits, but only from the setup, finish or pause screens. One extra: a bar that fills until the next lap. The launcher forces spruce's Nintendo-layout button map, so A is the button printed A whatever the Ports "Controller Mode" setting says. No sound, no saved setup, no cover art yet.
