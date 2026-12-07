```
 ██████╗ ██╗████████╗    ██╗    ██╗ █████╗ ██╗     ██╗
 ██╔══██╗██║╚══██╔══╝    ██║    ██║██╔══██╗██║     ██║
 ██████╔╝██║   ██║       ██║ █╗ ██║███████║██║     ██║
 ██╔═══╝ ██║   ██║       ██║███╗██║██╔══██║██║     ██║
 ██║     ██║   ██║       ╚███╔███╔╝██║  ██║███████╗███████╗
 ╚═╝     ╚═╝   ╚═╝        ╚══╝╚══╝ ╚═╝  ╚═╝╚══════╝╚══════╝
```

<div align="center">

### `F1 STRATEGY // YOU NEVER SEE THE TRACK`

*a race you run from the timing screen, on a Miyoo Flip or in a Mac window*

![language](https://img.shields.io/badge/language-rust-DEFF00?style=flat-square&labelColor=111111) ![platform](https://img.shields.io/badge/platform-miyoo_flip_(spruceOS)-DEFF00?style=flat-square&labelColor=111111) ![license](https://img.shields.io/badge/license-MIT-DEFF00?style=flat-square&labelColor=111111) ![sound files](https://img.shields.io/badge/sound_files-0-E83A30?style=flat-square&labelColor=111111) ![track](https://img.shields.io/badge/track_drawn-never-E83A30?style=flat-square&labelColor=111111)

[![a 20 second race, recorded from the game](.github/assets/brag.gif)](.github/assets/brag.mp4)

*one real 15-lap race, drawn by the game itself. [the version with sound](.github/assets/brag.mp4)*

</div>

---

## 🏁 What is this

Pit Wall is an F1 strategy game where you are the strategist, not the driver. There is no track and no car on screen. You get what the pit wall gets: a timing tower, your tyre's remaining life, and a strip that draws the gaps between six cars as distance.

Laps tick by on their own, one every two seconds. Your whole job is one decision made over and over: box now, or stay out. A stop costs 20 seconds (10 behind the safety car), tyres fall off a cliff when they run out of laps, rain shows up on the radar four laps early, and the rules want two dry compounds from you before the flag. The rivals do the same sums and will cover your undercut.

It was built for a Miyoo Flip V2 running spruceOS, and the same program opens a 640x480 window on a Mac. The driver has no opinions and never complains on the radio, which is the least realistic part.

```console
nick@pit-wall:~$ cargo run
[✓] 640x480 window open. five red lights, then lights out.
[i] lap 9: safety car. cheap stop on offer. you have two seconds to decide.
```

## 📟 The screen

| | feature | what it actually does |
|---|---|---|
| 01 | **gap road** | what it actually is: seconds drawn as pixels, leader at the right. a hollow block shows where you rejoin if you box this lap, and which position that is |
| 02 | **timing tower** | what it actually holds: six rows with gap to the leader, tyre compound and tyre age. rows slide when cars change places |
| 03 | **tyre life** | what it actually shows: one block per lap until the cliff. used laps go dark. past the cliff the lap times get ugly fast |
| 04 | **lap strip** | what it actually is: the whole race as one tick per lap. the current lap fills as it runs, the forecast rain lap turns blue |
| 05 | **weather** | what it actually does: slicks lose up to 10 seconds a lap on a wet track, inters overheat on a dry one. the ground darkens as it gets wetter |
| 06 | **safety car** | what it actually does: bunches the field and halves the cost of a stop, so the rejoin bracket shrinks from 20s to 10s |
| 07 | **rivals** | what it actually is: five cars that pick tyres by working out their fastest stint and react to your stop. three difficulty levels |
| 08 | **sound** | what it actually is: square-wave beeps computed by the game (start lights, box call, places gained and lost, safety car, rain, flag). no audio files exist |
| 09 | **the rest** | what it actually has: title screen, how-to-play page, three colour themes, three lap speeds, and saved records of races, wins and podiums |

## 📸 Evidence

| | |
|---|---|
| ![title screen](.github/assets/title.png) | ![safety car lap](.github/assets/safety-car.png) |
| the title screen, lights on | a safety car lap. the stop costs 10s, and the bracket says so |
| ![dusk theme](.github/assets/theme-dusk.png) | ![night theme](.github/assets/theme-night.png) |
| dusk theme | night theme |
| ![race screen](.github/assets/race.png) | |
| the race screen with the tyre picker open | |

These are drawn by the game's own code: `cargo test` renders the screens with no display attached and saves them as `.bmp` files in `target/`.

## 🚀 Run it

On a Mac you need Rust and SDL2 (`brew install sdl2`).

```bash
git clone https://github.com/nitrimandylis/pit-wall.git
cd pit-wall
cargo run
```

Keys: arrows, Enter or Space for A, Backspace or Esc for B, P for Start, Q for Select. The linker path in `.cargo/config.toml` assumes Homebrew on Apple Silicon.

### On a Miyoo Flip (spruceOS)

The build cross-compiles for aarch64 and links against the SDL2 that spruceOS ships, so it needs a copy of a spruce SD card on your computer, plus rustup's `aarch64-unknown-linux-gnu` target, `zig` and `cargo-zigbuild`.

```bash
CARD_MIRROR=/path/to/a/copy/of/your/card ./build-flip.sh
```

It writes a Ports entry to `dist/` (`Pit Wall.sh`, a `pitwall/` folder and the cover image). If the card is mounted at `/Volumes/SPRUCE` it copies everything into `Roms/ports` itself; otherwise copy the contents of `dist/` there by hand. Then launch Pit Wall from Ports.

Tested on one Miyoo Flip V2. Other spruceOS devices have not been tried.

## 🔩 Under the hood

| file | job |
|---|---|
| `src/race.rs` | the whole simulation: tyres, lap times, weather, safety car, rivals. no drawing and no input, so it runs in tests on its own |
| `src/main.rs` | the SDL2 front end: buttons, every screen, the motion after each lap |
| `src/font.rs` | a public-domain 8x8 pixel font as a table of bytes ([font8x8](https://github.com/dhepper/font8x8) by Daniel Hepper) |
| `src/sound.rs` | turns a list of notes into square-wave samples and hands them to SDL |
| `src/save.rs` | settings and records in a small `name=number` text file |
| `build-flip.sh` | cross-compiles for the Flip and lays out the Ports entry |
| `flip/` | the launcher script and the cover image for the Ports menu |

Everything on screen is a filled rectangle or text from that 8x8 font. There are no image or font files in the game, and the binary ships beside a copy of SDL2 because the one built into the Flip is too old for the Rust bindings.

**Stack:** Rust · SDL2 · cargo-zigbuild · spruceOS Ports

---

<div align="center">

**[Nick Trimandylis](https://github.com/nitrimandylis)**

`BOX BOX BOX`

MIT licensed.

</div>
