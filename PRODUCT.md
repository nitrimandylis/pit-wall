# Pit Wall

## What it is

An F1 strategy game where you are the strategist and only see the timing screen. Laps tick by live (1, 2 or 3 seconds each). You call the car in and choose soft, medium, hard or inter tyres. Races have rain with a radar warning, safety cars that make stops cheap, and rivals that cover undercuts and pick tyres by working out the fastest stint.

One program for the Miyoo Flip (spruceOS Ports) and the Mac (640x480 window, `cargo run`). Version 1.1.0.

## What is in it

- Title screen (RACE, SETTINGS, HOW TO PLAY, QUIT) with the five start lights, which also count in every race.
- Race setup: race length (15, 25, 40 laps), rival difficulty, starting tyre. Not saved between launches.
- Race screen, chosen from three mockups on 2026-12-07:
  - a timing tower on the left;
  - your own car on the right: position, last lap in purple, green or white, tyre life as one block per lap until the cliff, gaps ahead and behind;
  - the gap road underneath: seconds drawn as distance, with a hollow block showing where you rejoin if you box now;
  - a top strip with one tick per lap. The current lap fills as it runs and the forecast rain lap is blue.
- Motion: after each lap, cars and rows move to their new places in 0.3s, a car that pitted flashes in its new tyre's colour, and your row flashes green or red for a place gained or lost. Then the screen stands still, so gaps are never stale while you decide.
- Sound: square-wave tunes computed by the game, no sound files, for the events about you (start lights, box call, your stop, place gained or lost, safety car, rain, tyre past the cliff, flag) and menu ticks. At most one tune per lap. If no sound device opens the game runs silent.
- Settings: colour theme (DAY, DUSK, NIGHT), lap speed, sound on or off, clear records. A theme sets only the ground and the accent for your own car, because tyre, flag and lap time colours carry meaning.
- Records (races, wins, podiums) and settings are saved in `pitwall-save.txt` in the game's folder.

## Buttons

D-pad, A, B, Start. B goes back in menus. In a race, Select returns to the title, but only from the pause screen. On the Mac: arrows, Enter or Space, Backspace or Esc, P, Q.

## Code

- `src/race.rs`: the whole simulation, with no input or drawing.
- `src/main.rs`: the SDL2 front end. Everything on screen is a filled rectangle or 8x8 font text.
- `src/font.rs`: a public-domain 8x8 pixel font, drawn at whole-number scales.
- `src/sound.rs`, `src/save.rs`: tunes, and the save file.
- `cargo test` also draws the screens with no display and saves them to `target/*.bmp`. The README screenshots and the Ports cover (`flip/Pit Wall.png`) come from those.

## Flip build

`./build-flip.sh` cross-compiles with cargo-zigbuild (aarch64, glibc 2.28), links against the SDL2 2.32 that the spruce menu runs on, and ships a copy of it beside the game, because the Flip's built-in SDL2 is too old for the sdl2 crate. A static binary does not work: SDL2 must load the Flip's display driver at run time. The launcher forces spruce's Nintendo-layout button map, so A is the button printed A whatever the Ports "Controller Mode" setting says.

## Where it is headed

Nothing is planned. Ideas that came up and were not built: driver pace orders (push, save), a race report on the finish screen, a season with several tracks, remembering the race setup.
