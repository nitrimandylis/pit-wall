// Pit Wall. You are the strategist and only see the timing screen.
// Laps tick by on their own. One program for the Miyoo Flip and the Mac:
//   Flip: D-pad, A, B, Start, Select.
//   Mac:  arrows, Enter or Space = A, Backspace or Esc = B, P = Start, Q = Select.
// All race logic lives in race.rs; this file only reads buttons and draws.
// Everything on screen is a filled rectangle or 8x8 font text, on a 640x480 screen.

mod font;
mod race;
mod save;
mod sound;

use race::{Car, Difficulty, PIT_LOSS, PIT_TYRES, Race, SC_PIT_LOSS, Setup, Tyre};
use save::Save;
use sdl2::controller::{Button as PadButton, GameController};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;
use sound::{Sound, Tune};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// The lap speeds in the settings: a name and how many seconds one lap takes.
const SPEEDS: [(&str, f64); 3] = [("FAST 1s", 1.0), ("NORMAL 2s", 2.0), ("SLOW 3s", 3.0)];
const SLIDE_SECONDS: f64 = 0.3; // how long cars and rows take to move to their new places
const FLASH_SECONDS: f64 = 0.45; // how long a row flash takes to fade
const SCREEN_W: i32 = 640;
const SCREEN_H: i32 = 480;
const LEFT: i32 = 16; // left margin in pixels

const WHITE: Color = Color::RGB(236, 236, 230);
const GREY: Color = Color::RGB(150, 148, 140);
const DARK: Color = Color::RGB(74, 72, 70);
const RED: Color = Color::RGB(232, 58, 48);
const YELLOW: Color = Color::RGB(245, 205, 40);
const GREEN: Color = Color::RGB(60, 200, 95);
const BLUE: Color = Color::RGB(70, 150, 255);
const PURPLE: Color = Color::RGB(190, 90, 255);

// A colour theme. Tyre, flag and lap time colours carry meaning, so they never change.
// A theme only sets the ground (dry and soaked) and the accent used for your own car.
struct Theme {
    name: &'static str,
    dry: Color,
    wet: Color,
    accent: Color,
}

const THEMES: [Theme; 3] = [
    // Daylight: grey tarmac and the fluorescent yellow of a pit board.
    Theme { name: "DAY", dry: Color::RGB(37, 36, 35), wet: Color::RGB(12, 20, 36), accent: Color::RGB(222, 255, 0) },
    // A twilight race: the sky's plum on the ground, sunset orange for you.
    Theme { name: "DUSK", dry: Color::RGB(54, 30, 44), wet: Color::RGB(20, 16, 44), accent: Color::RGB(255, 150, 50) },
    // A night race under floodlights: near-black blue, cold floodlight cyan for you.
    Theme { name: "NIGHT", dry: Color::RGB(6, 10, 22), wet: Color::RGB(4, 18, 44), accent: Color::RGB(80, 220, 255) },
];

enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    Start,
    Select,
}

// The window, the buttons and the drawing, in one place.
struct Console {
    canvas: Canvas<Window>,
    events: sdl2::EventPump,
    _pads: Vec<GameController>, // opened controllers must stay alive or their events stop
    save: Save, // settings and records, see save.rs
    sound: Sound,
}

impl Console {
    fn start() -> Console {
        let sdl = sdl2::init().unwrap();
        let video = sdl.video().unwrap();
        let pad_system = sdl.game_controller().unwrap();
        let window = video.window("Pit Wall", SCREEN_W as u32, SCREEN_H as u32).build().unwrap();
        let canvas = window.into_canvas().build().unwrap();
        let events = sdl.event_pump().unwrap();
        let sound = Sound::start(&sdl);

        let mut pads = Vec::new();
        for i in 0..pad_system.num_joysticks().unwrap() {
            if pad_system.is_game_controller(i) {
                pads.push(pad_system.open(i).unwrap());
            }
        }
        // A save file edited by hand could name a theme or speed that does not exist.
        let mut save = Save::load();
        save.theme = save.theme.min(THEMES.len() - 1);
        save.speed = save.speed.min(SPEEDS.len() - 1);
        Console { canvas, events, _pads: pads, save, sound }
    }

    // Wait up to `timeout` for a button press.
    fn read_button(&mut self, timeout: Duration) -> Option<Button> {
        let event = self.events.wait_event_timeout(timeout.as_millis() as u32)?;
        match event {
            // The window was closed, or spruce asked the game to stop.
            Event::Quit { .. } => std::process::exit(0),
            Event::KeyDown { keycode: Some(key), repeat: false, .. } => match key {
                Keycode::Up => Some(Button::Up),
                Keycode::Down => Some(Button::Down),
                Keycode::Left => Some(Button::Left),
                Keycode::Right => Some(Button::Right),
                Keycode::Return | Keycode::Space => Some(Button::A),
                Keycode::Backspace | Keycode::Escape => Some(Button::B),
                Keycode::P => Some(Button::Start),
                Keycode::Q => Some(Button::Select),
                _ => None,
            },
            Event::ControllerButtonDown { button, .. } => match button {
                PadButton::DPadUp => Some(Button::Up),
                PadButton::DPadDown => Some(Button::Down),
                PadButton::DPadLeft => Some(Button::Left),
                PadButton::DPadRight => Some(Button::Right),
                PadButton::A => Some(Button::A),
                PadButton::B => Some(Button::B),
                PadButton::Start => Some(Button::Start),
                PadButton::Back => Some(Button::Select),
                _ => None,
            },
            _ => None,
        }
    }

    // Play a tune, unless sound is switched off in the settings.
    fn play(&self, tune: Tune) {
        if self.save.sound {
            self.sound.play(tune);
        }
    }

    // The theme's colour for your own car and everything about it.
    fn accent(&self) -> Color {
        THEMES[self.save.theme].accent
    }

    // The ground darkens from the theme's dry colour to its wet colour as the track gets wet.
    fn ground(&self, wet: f64) -> Color {
        let theme = &THEMES[self.save.theme];
        mix(theme.dry, theme.wet, wet.clamp(0.0, 1.0))
    }

    fn clear(&mut self, colour: Color) {
        self.canvas.set_draw_color(colour);
        self.canvas.clear();
    }

    fn show(&mut self) {
        self.canvas.present();
    }

    // A filled rectangle. Sizes of zero or less draw nothing.
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, colour: Color) {
        if w > 0 && h > 0 {
            self.canvas.set_draw_color(colour);
            self.canvas.fill_rect(Rect::new(x, y, w as u32, h as u32)).unwrap();
        }
    }

    // A hollow rectangle with sides 2 pixels thick.
    fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, colour: Color) {
        self.rect(x, y, w, 2, colour);
        self.rect(x, y + h - 2, w, 2, colour);
        self.rect(x, y, 2, h, colour);
        self.rect(x + w - 2, y, 2, h, colour);
    }

    // Text with its top left corner at (x, y). One character is 8 * scale pixels wide and tall.
    fn text(&mut self, x: i32, y: i32, text: &str, scale: i32, colour: Color) {
        let mut x = x;
        for ch in text.bytes() {
            let index = ch.wrapping_sub(font::FIRST_CHAR) as usize;
            // Characters outside the font (anything not plain ASCII) are left blank.
            if index < font::GLYPHS.len() {
                let glyph = font::GLYPHS[index];
                for line in 0..8 {
                    for pixel in 0..8 {
                        if glyph[line as usize] & (1 << pixel) != 0 {
                            self.rect(x + pixel * scale, y + line * scale, scale, scale, colour);
                        }
                    }
                }
            }
            x += 8 * scale;
        }
    }
}

fn tyre_colour(tyre: Tyre) -> Color {
    match tyre {
        Tyre::Soft => RED,
        Tyre::Medium => YELLOW,
        Tyre::Hard => WHITE,
        Tyre::Inter => GREEN,
    }
}

// Blend two colours. `amount` 0.0 gives `from`, 1.0 gives `to`.
fn mix(from: Color, to: Color, amount: f64) -> Color {
    let blend = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * amount) as u8;
    Color::RGB(blend(from.r, to.r), blend(from.g, to.g), blend(from.b, to.b))
}

// Move an index one step left or right, wrapping around at the ends.
fn cycle(index: usize, step: i32, length: usize) -> usize {
    let moved = index as i32 + step;
    moved.rem_euclid(length as i32) as usize
}

// A tyre seen from the side: a ring in the compound's colour with its letter inside.
// It is 28 x 28 pixels and made of three rectangles.
fn draw_tyre(console: &mut Console, x: i32, y: i32, tyre: Tyre) {
    let colour = tyre_colour(tyre);
    console.rect(x + 4, y, 20, 28, colour);
    console.rect(x, y + 4, 28, 20, colour);
    console.rect(x + 4, y + 4, 20, 20, Color::RGB(16, 16, 16));
    console.text(x + 6, y + 6, &tyre.letter().to_string(), 2, colour);
}

// One line of a menu with a value to change: "> Race length    < 25 laps >".
fn option_row(console: &mut Console, y: i32, selected: bool, label: &str, value: &str) {
    let marker = if selected { ">" } else { " " };
    let colour = if selected { console.accent() } else { WHITE };
    console.text(LEFT, y, &format!("{marker} {label:<14} < {value} >"), 2, colour);
}

// The five start lights on their gantry. `lit` is how many are on, counted from the left.
fn draw_lights(console: &mut Console, x: i32, y: i32, lit: usize) {
    console.rect(x, y, 286, 60, Color::RGB(12, 12, 12));
    for i in 0..5 {
        let light_x = x + 8 + 55 * i as i32;
        let colour = if i < lit { RED } else { Color::RGB(60, 18, 16) };
        // A round light from two rectangles.
        console.rect(light_x + 8, y + 8, 28, 44, colour);
        console.rect(light_x, y + 16, 44, 28, colour);
    }
}

// Wait without reading buttons. Presses made during the wait are thrown away.
fn pause(console: &mut Console, time: Duration) {
    let end = Instant::now() + time;
    while Instant::now() < end {
        console.read_button(end.saturating_duration_since(Instant::now()));
    }
}

// The sound a button makes in a menu.
fn menu_sound(console: &Console, button: &Button) {
    match button {
        Button::Up | Button::Down | Button::Left | Button::Right => console.play(Tune::Move),
        Button::A => console.play(Tune::Select),
        Button::B | Button::Select => console.play(Tune::Back),
        Button::Start => {}
    }
}

#[derive(Clone, Copy)]
enum MenuChoice {
    Race,
    Settings,
    Help,
    Quit,
}

const MENU: [(&str, MenuChoice); 4] = [
    ("RACE", MenuChoice::Race),
    ("SETTINGS", MenuChoice::Settings),
    ("HOW TO PLAY", MenuChoice::Help),
    ("QUIT", MenuChoice::Quit),
];

fn draw_title(console: &mut Console, row: usize, lit: usize) {
    console.clear(console.ground(0.0));
    console.text(LEFT, 40, "PIT", 9, console.accent());
    console.text(LEFT, 116, "WALL", 9, console.accent());
    draw_lights(console, 336, 52, lit);
    for (i, (name, _)) in MENU.iter().enumerate() {
        let y = 222 + 38 * i as i32;
        if i == row {
            console.text(LEFT, y, ">", 3, console.accent());
            console.text(LEFT + 40, y, name, 3, console.accent());
        } else {
            console.text(LEFT + 40, y, name, 3, WHITE);
        }
    }
    let save = console.save;
    let records = format!("Races {}   Wins {}   Podiums {}", save.races, save.wins, save.podiums);
    console.text(LEFT, 400, &records, 2, GREY);
    console.text(LEFT, 456, "Up/Down choose   A select", 2, GREY);
    let version = concat!("v", env!("CARGO_PKG_VERSION"));
    console.text(SCREEN_W - LEFT - 16 * version.len() as i32, 456, version, 2, DARK);
}

// `animate` runs the start lights once: on one by one, then all out.
fn title_screen(console: &mut Console, animate: bool) -> MenuChoice {
    let opened = Instant::now();
    let mut row = 0;
    loop {
        // One step every 400 ms: steps 0 to 4 light a lamp each, 5 and 6 hold, then lights out.
        let step = opened.elapsed().as_millis() / 400;
        let animating = animate && step <= 6;
        let lit = if animating { (step as usize + 1).min(5) } else { 0 };
        draw_title(console, row, lit);
        console.show();

        let wait = if animating { Duration::from_millis(50) } else { Duration::from_secs(1) };
        let button = console.read_button(wait);
        if let Some(button) = &button {
            menu_sound(console, button);
        }
        match button {
            Some(Button::Up) => row = cycle(row, -1, MENU.len()),
            Some(Button::Down) => row = cycle(row, 1, MENU.len()),
            Some(Button::A) => return MENU[row].1,
            Some(Button::Select) => return MenuChoice::Quit,
            _ => {}
        }
    }
}

fn draw_setup(console: &mut Console, setup: &Setup, row: usize) {
    console.clear(console.ground(0.0));
    console.text(LEFT, 40, "RACE", 6, console.accent());
    option_row(console, 160, row == 0, "Race length", &format!("{} laps", setup.laps));
    option_row(console, 192, row == 1, "Rivals", setup.difficulty.name());
    option_row(console, 224, row == 2, "Starting tyre", &setup.start_tyre.letter().to_string());
    draw_tyre(console, 480, 218, setup.start_tyre);
    console.text(LEFT, 434, "Up/Down choose   Left/Right change", 2, GREY);
    console.text(LEFT, 456, "A start   B back", 2, GREY);
}

// Returns true to start the race, false to go back to the title.
fn setup_screen(console: &mut Console, setup: &mut Setup) -> bool {
    let lap_options = [15, 25, 40];
    let difficulties = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
    let start_tyres = [Tyre::Soft, Tyre::Medium, Tyre::Hard];
    let mut row = 0;

    loop {
        draw_setup(console, setup, row);
        console.show();

        let Some(button) = console.read_button(Duration::from_secs(1)) else {
            continue;
        };
        menu_sound(console, &button);
        // +1 for Right, -1 for Left, 0 otherwise.
        let step: i32 = match button {
            Button::Up => {
                row = cycle(row, -1, 3);
                0
            }
            Button::Down => {
                row = cycle(row, 1, 3);
                0
            }
            Button::Left => -1,
            Button::Right => 1,
            Button::A => return true,
            Button::B | Button::Select => return false,
            _ => 0,
        };
        if step == 0 {
            continue;
        }

        if row == 0 {
            let i = lap_options.iter().position(|&l| l == setup.laps).unwrap();
            setup.laps = lap_options[cycle(i, step, lap_options.len())];
        } else if row == 1 {
            let i = difficulties.iter().position(|&d| d == setup.difficulty).unwrap();
            setup.difficulty = difficulties[cycle(i, step, difficulties.len())];
        } else {
            let i = start_tyres.iter().position(|&t| t == setup.start_tyre).unwrap();
            setup.start_tyre = start_tyres[cycle(i, step, start_tyres.len())];
        }
    }
}

fn draw_settings(console: &mut Console, row: usize) {
    console.clear(console.ground(0.0));
    console.text(LEFT, 40, "SETTINGS", 6, console.accent());
    option_row(console, 160, row == 0, "Colours", THEMES[console.save.theme].name);
    option_row(console, 192, row == 1, "Lap speed", SPEEDS[console.save.speed].0);
    option_row(console, 224, row == 2, "Sound", if console.save.sound { "ON" } else { "OFF" });
    let colour = if row == 3 { console.accent() } else { WHITE };
    let marker = if row == 3 { ">" } else { " " };
    console.text(LEFT, 256, &format!("{marker} Clear records"), 2, colour);
    let save = console.save;
    let records = format!("Races {}   Wins {}   Podiums {}", save.races, save.wins, save.podiums);
    console.text(LEFT, 400, &records, 2, GREY);
    console.text(LEFT, 434, "Up/Down choose   Left/Right change", 2, GREY);
    let hint = if row == 3 { "A clear   B back" } else { "B back" };
    console.text(LEFT, 456, hint, 2, GREY);
}

// Changes show at once and are saved when you leave the screen.
fn settings_screen(console: &mut Console) {
    let mut row = 0;
    loop {
        draw_settings(console, row);
        console.show();

        let Some(button) = console.read_button(Duration::from_secs(1)) else {
            continue;
        };
        menu_sound(console, &button);
        let step: i32 = match button {
            Button::Up => {
                row = cycle(row, -1, 4);
                0
            }
            Button::Down => {
                row = cycle(row, 1, 4);
                0
            }
            Button::Left => -1,
            Button::Right => 1,
            Button::A if row == 3 => {
                console.save.races = 0;
                console.save.wins = 0;
                console.save.podiums = 0;
                0
            }
            Button::B | Button::Select => {
                console.save.store();
                return;
            }
            _ => 0,
        };
        if step != 0 && row == 0 {
            console.save.theme = cycle(console.save.theme, step, THEMES.len());
        } else if step != 0 && row == 1 {
            console.save.speed = cycle(console.save.speed, step, SPEEDS.len());
        } else if step != 0 && row == 2 {
            console.save.sound = !console.save.sound;
            console.play(Tune::Select); // so switching it on can be heard
        }
    }
}

fn draw_help(console: &mut Console) {
    console.clear(console.ground(0.0));
    console.text(LEFT, 16, "HOW TO PLAY", 4, console.accent());
    let lines = [
        "You call the stops. The driver drives.",
        "",
        "A   pick a tyre. The car boxes at the",
        "    end of the lap. B cancels it.",
        "A stop costs 20s, or 10s behind the",
        "safety car.",
        "",
        "",
        "",
        "",
        "",
        "Past its last block a tyre falls off",
        "the cliff: 1.5s slower every lap.",
        "Use two dry compounds or you are",
        "disqualified. Inters lift that rule.",
        "A blue lap tick means rain is coming.",
        "The hollow block on the road is where",
        "you rejoin if you box now.",
    ];
    for (i, line) in lines.iter().enumerate() {
        console.text(LEFT, 64 + 20 * i as i32, line, 2, WHITE);
    }
    // The four tyres sit in the gap left in the text above.
    let notes = ["fast", "", "slow", "for a wet track"];
    for (i, tyre) in PIT_TYRES.iter().enumerate() {
        let x = LEFT + 152 * (i as i32 % 2) * 2;
        let y = 206 + 36 * (i as i32 / 2);
        draw_tyre(console, x, y, *tyre);
        let text = if tyre.is_slick() {
            format!("{} laps {}", tyre.cliff(), notes[i])
        } else {
            String::from(notes[i])
        };
        console.text(x + 36, y + 6, &text, 2, GREY);
    }
    console.text(LEFT, 456, "B back", 2, GREY);
}

fn help_screen(console: &mut Console) {
    loop {
        draw_help(console);
        console.show();
        match console.read_button(Duration::from_secs(1)) {
            Some(Button::A) | Some(Button::B) | Some(Button::Select) => {
                console.play(Tune::Back);
                return;
            }
            _ => {}
        }
    }
}

// Where a car was before the last lap ran.
#[derive(Clone, Copy)]
struct Spot {
    code: &'static str,
    row: usize, // 0 = leader
    gap: f64,   // seconds behind the leader
    age: u32,   // laps on its tyres
}

fn snapshot(race: &Race) -> Vec<Spot> {
    let leader = race.cars[0].total;
    let mut spots = Vec::new();
    for (row, car) in race.cars.iter().enumerate() {
        spots.push(Spot { code: car.code, row, gap: car.total - leader, age: car.age });
    }
    spots
}

// The short motion after a lap: cars and rows move from their old spots to the
// new ones, and some rows flash. After SLIDE_SECONDS everything stands still
// again, so the gaps on screen are only out of date for a moment.
struct Motion {
    old: Vec<Spot>,
    flashes: Vec<(&'static str, Color)>, // which cars flash, and in what colour
    slide: f64, // 0.0 = still at the old spots, 1.0 = arrived
    flash: f64, // 1.0 = flash at full strength, 0.0 = gone
}

impl Motion {
    fn still() -> Motion {
        Motion { old: Vec::new(), flashes: Vec::new(), slide: 1.0, flash: 0.0 }
    }

    // Where to draw this car right now: its row and its gap, part way from old to new.
    fn place(&self, car: &Car, row: usize, gap: f64) -> (f64, f64) {
        for spot in &self.old {
            if spot.code == car.code {
                let row_now = spot.row as f64 + (row as f64 - spot.row as f64) * self.slide;
                let gap_now = spot.gap + (gap - spot.gap) * self.slide;
                return (row_now, gap_now);
            }
        }
        (row as f64, gap)
    }

    fn flash_colour(&self, car: &Car) -> Option<Color> {
        for (code, colour) in &self.flashes {
            if *code == car.code {
                return Some(*colour);
            }
        }
        None
    }
}

// Ease in and out: start slowly, move fast in the middle, stop slowly.
// `t` and the result both go from 0.0 to 1.0.
fn ease(t: f64) -> f64 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (2.0 - 2.0 * t).powi(3) / 2.0
    }
}

// The timing tower: one row per car, 36 pixels apart, starting at y = 62.
fn draw_tower(console: &mut Console, cars: &[Car], motion: &Motion) {
    let leader = cars[0].total;
    // Draw your own row last, so it passes over the others while rows change places.
    let mut order: Vec<usize> = (0..cars.len()).filter(|&i| !cars[i].player).collect();
    order.extend((0..cars.len()).filter(|&i| cars[i].player));

    for i in order {
        let car = &cars[i];
        let (row_now, _) = motion.place(car, i, car.total - leader);
        let y = 62 + (36.0 * row_now) as i32;
        let plain = Color::RGB(22, 22, 22);
        let mut row_colour = if car.player { mix(plain, console.accent(), 0.3) } else { plain };
        if let Some(flash) = motion.flash_colour(car) {
            row_colour = mix(row_colour, flash, 0.7 * motion.flash);
        }
        console.rect(LEFT, y, 324, 34, row_colour);
        // Position number on a white tile.
        console.rect(LEFT, y, 36, 34, WHITE);
        console.text(LEFT + 6, y + 5, &(i + 1).to_string(), 3, Color::RGB(16, 16, 16));
        let name_colour = if car.player { console.accent() } else { WHITE };
        console.text(LEFT + 46, y + 5, car.code, 3, name_colour);
        let gap = if i == 0 {
            String::from("LEADER")
        } else {
            format!("+{:.1}", car.total - leader)
        };
        console.text(LEFT + 130, y + 9, &gap, 2, WHITE);
        draw_tyre(console, LEFT + 240, y + 3, car.tyre);
        console.text(LEFT + 280, y + 9, &format!("{:>2}", car.age), 2, WHITE);
    }
}

// The top strip: the whole race as one tick per lap.
// Done laps are light, the current lap fills up as it runs, and the lap where
// the radar expects rain is blue with drops under it.
fn draw_lap_ticks(console: &mut Console, race: &Race, lap_progress: f64) {
    let step = (SCREEN_W - 2 * LEFT) as f64 / race.laps as f64;
    let width = step as i32 - 3;
    let current = race.lap + 1;
    let rain_lap = race.forecast().map(|laps| race.lap + laps);
    for lap in 1..=race.laps {
        let x = LEFT + ((lap - 1) as f64 * step) as i32;
        let colour = if lap < current { Color::RGB(196, 194, 184) } else { DARK };
        console.rect(x, 30, width, 14, colour);
        if lap == current {
            let filled = (width as f64 * lap_progress.clamp(0.0, 1.0)) as i32;
            let bar = if race.safety_car > 0 { YELLOW } else { console.accent() };
            console.rect(x, 30, filled, 14, bar);
        }
        if rain_lap == Some(lap) {
            console.rect(x, 30, width, 14, Color::RGB(38, 74, 140));
            console.rect(x + 2, 47, 2, 5, BLUE);
            console.rect(x + width / 2, 51, 2, 5, BLUE);
            console.rect(x + width - 3, 46, 2, 5, BLUE);
        }
    }
}

// The right-hand panel: everything about your own car.
// `lap_colour` is the colour of the last lap time (purple, green or white).
fn draw_player_panel(console: &mut Console, race: &Race, lap_colour: Color) {
    let x = 356;
    let player = race.player();
    let position = race.player_position();
    console.text(x, 68, &format!("P{position}"), 7, console.accent());
    console.text(x + 122, 68, "LAST LAP", 2, GREY);
    console.text(x + 122, 92, &format!("{:.2}", player.last_lap), 3, lap_colour);

    // Tyre life: one block per lap until the cliff. Laps already used go dark.
    let cliff = player.tyre.cliff() as i32;
    let colour = tyre_colour(player.tyre);
    console.text(x, 140, &player.tyre.letter().to_string(), 5, colour);
    let pitch = 220 / cliff;
    for i in 0..cliff {
        let block = if i < player.age as i32 { mix(colour, Color::RGB(20, 20, 20), 0.75) } else { colour };
        console.rect(x + 48 + i * pitch, 144, pitch - 2, 30, block);
    }
    if player.age as i32 <= cliff {
        console.text(x, 188, &format!("lap {} of {}", player.age, cliff), 2, GREY);
    } else {
        console.text(x, 188, &format!("{} past the cliff", player.age as i32 - cliff), 2, RED);
    }

    // The two gaps that matter: the car ahead and the car behind.
    if position > 1 {
        let ahead = &race.cars[position - 2];
        console.text(x, 214, &format!("AHEAD  {} +{:.1}", ahead.code, player.total - ahead.total), 2, WHITE);
    }
    if position < race.cars.len() {
        let behind = &race.cars[position];
        console.text(x, 234, &format!("BEHIND {} +{:.1}", behind.code, behind.total - player.total), 2, WHITE);
    }
    if let Some(tyre) = player.box_call() {
        console.text(x, 260, "BOX BOX for", 2, YELLOW);
        console.text(x + 12 * 16, 260, &tyre.letter().to_string(), 2, tyre_colour(tyre));
    }
}

// The gap road: seconds drawn as distance, leader at the right.
// Each car is a block in its tyre colour with its position number above it.
// The hollow block is where you would rejoin if you boxed now.
fn draw_gap_road(console: &mut Console, race: &Race, motion: &Motion) {
    let road_y = 322;
    let right = 606; // x of the leader
    let player = race.player();
    let leader = race.cars[0].total;
    let pit_loss = if race.safety_car > 0 { SC_PIT_LOSS } else { PIT_LOSS };
    let player_gap = player.total - leader;
    let last_gap = race.cars[race.cars.len() - 1].total - leader;

    // Zoom so the last car and the pit exit both fit, but never past 40 pixels per second.
    let seconds_shown = last_gap.max(player_gap + pit_loss) + 2.0;
    let scale = (580.0 / seconds_shown).min(40.0);

    let road = mix(console.ground(race.wet), WHITE, 0.12);
    let edge = mix(console.ground(race.wet), WHITE, 0.4);
    console.rect(0, road_y, SCREEN_W, 36, road);
    console.rect(0, road_y, SCREEN_W, 2, edge);
    console.rect(0, road_y + 34, SCREEN_W, 2, edge);
    // A notch every 5 seconds.
    let mut second = 0.0;
    while second <= seconds_shown {
        console.rect(right - (second * scale) as i32, road_y + 34, 2, 8, edge);
        second += 5.0;
    }

    for (i, car) in race.cars.iter().enumerate() {
        let (_, gap_now) = motion.place(car, i, car.total - leader);
        let x = right - (gap_now * scale) as i32;
        // Neighbours alternate between two label heights so close cars stay readable.
        let label_y = if i % 2 == 0 { 286 } else { 304 };
        let colour = if car.player { console.accent() } else { WHITE };
        console.text(x - 8, label_y, &(i + 1).to_string(), 2, colour);
        console.rect(x - 5, road_y + 5, 10, 26, tyre_colour(car.tyre));
    }

    // Where you come out if you box now, and the position that gives you.
    // The hollow block moves with your car while it slides.
    let (_, player_gap_now) = motion.place(player, race.player_position() - 1, player_gap);
    let player_x = right - (player_gap_now * scale) as i32;
    let exit_x = right - ((player_gap_now + pit_loss) * scale) as i32;
    let exit_time = player.total + pit_loss;
    let cars_ahead = race.cars.iter().filter(|car| !car.player && car.total < exit_time).count();
    console.outline(exit_x - 6, road_y + 5, 12, 26, console.accent());
    console.rect(exit_x, road_y + 50, player_x - exit_x, 2, console.accent());
    console.rect(exit_x, road_y + 44, 2, 14, console.accent());
    console.rect(player_x, road_y + 44, 2, 14, console.accent());
    let caption = format!("box now: {pit_loss:.0}s, out P{}", cars_ahead + 1);
    console.text(exit_x + 10, road_y + 56, &caption, 2, console.accent());
}

// `lap_progress` is how far the current lap has run, from 0.0 to 1.0.
fn draw_race(console: &mut Console, race: &Race, motion: &Motion, picker: Option<usize>, paused: bool, lap_progress: f64, lap_colour: Color) {
    console.clear(console.ground(race.wet));

    console.text(LEFT, 8, &format!("LAP {}/{}", race.lap, race.laps), 2, WHITE);
    if race.safety_car > 0 {
        console.text(232, 8, "SAFETY CAR", 2, YELLOW);
        // Yellow flags down both sides of the screen.
        console.rect(0, 0, 6, SCREEN_H, YELLOW);
        console.rect(SCREEN_W - 6, 0, 6, SCREEN_H, YELLOW);
    }
    let track = if race.wet < 0.05 {
        String::from("DRY")
    } else if race.wet < 0.35 {
        format!("DAMP {:.0}%", race.wet * 100.0)
    } else {
        format!("WET {:.0}%", race.wet * 100.0)
    };
    let track_colour = if race.wet < 0.05 { WHITE } else { BLUE };
    console.text(SCREEN_W - LEFT - 16 * track.len() as i32, 8, &track, 2, track_colour);

    draw_lap_ticks(console, race, lap_progress);
    draw_tower(console, &race.cars, motion);
    draw_player_panel(console, race, lap_colour);
    draw_gap_road(console, race, motion);

    // The two newest radio messages.
    let newest = race.messages.iter().rev().take(2).rev();
    for (i, message) in newest.enumerate() {
        console.text(LEFT, 402 + 18 * i as i32, message, 2, Color::RGB(196, 194, 184));
    }

    if paused {
        console.text(LEFT, 440, "PAUSED", 2, YELLOW);
        console.text(LEFT, 460, "Start resume   Select menu", 2, GREY);
    } else if let Some(index) = picker {
        let pit_loss = if race.safety_car > 0 { SC_PIT_LOSS } else { PIT_LOSS };
        console.text(LEFT, 446, "Box for:", 2, WHITE);
        for (i, tyre) in PIT_TYRES.iter().enumerate() {
            let x = LEFT + 150 + 44 * i as i32;
            if i == index {
                console.outline(x - 4, 436, 36, 36, console.accent());
            }
            draw_tyre(console, x, 440, *tyre);
        }
        console.text(350, 440, &format!("costs {pit_loss:.0}s"), 2, WHITE);
        console.text(350, 460, "A yes  B no", 2, GREY);
    } else {
        console.text(LEFT, 460, "A box   B cancel call   Start pause", 2, GREY);
    }
}

// Returns true to race again, false to go back to the title.
fn race_screen(console: &mut Console, setup: &Setup) -> bool {
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
    let mut race = Race::new(setup, seed);
    let lap_seconds = SPEEDS[console.save.speed].1;
    let lap_length = Duration::from_secs_f64(lap_seconds);

    // The start: five red lights come on one by one, then lights out and the race is on.
    for lit in 1..=5 {
        draw_race(console, &race, &Motion::still(), None, false, 0.0, WHITE);
        draw_lights(console, 177, 150, lit);
        console.show();
        console.play(Tune::Light);
        pause(console, Duration::from_millis(500));
    }
    console.play(Tune::Go);

    let mut next_lap = Instant::now() + lap_length;
    let mut picker: Option<usize> = None; // the highlighted tyre while choosing
    let mut paused = false;
    // For the lap time colour: purple = fastest lap of anyone, green = your own best.
    let mut your_best = f64::MAX;
    let mut race_best = f64::MAX;
    let mut lap_colour = WHITE;
    let mut motion = Motion::still();
    let mut lap_at = Instant::now(); // when the last lap ticked, the start of its motion

    while !race.finished() {
        let since_lap = lap_at.elapsed().as_secs_f64();
        motion.slide = ease((since_lap / SLIDE_SECONDS).min(1.0));
        motion.flash = (1.0 - since_lap / FLASH_SECONDS).max(0.0).powi(2);
        // Redraw fast while things move, slowly otherwise (the lap tick still fills).
        let frame = Duration::from_millis(if since_lap < FLASH_SECONDS { 16 } else { 50 });

        let time_left = next_lap.saturating_duration_since(Instant::now());
        let lap_progress = if paused { 0.0 } else { 1.0 - time_left.as_secs_f64() / lap_seconds };
        draw_race(console, &race, &motion, picker, paused, lap_progress, lap_colour);
        console.show();

        // Never wait past the end of the lap.
        let wait = if paused { frame } else { frame.min(time_left) };
        match (console.read_button(wait), picker) {
            // Select only leaves from the pause screen, so one slip cannot end a race.
            (Some(Button::Select), _) if paused => return false,
            (Some(Button::Start), _) => {
                console.play(Tune::Select);
                paused = !paused;
                next_lap = Instant::now() + lap_length;
            }
            _ if paused => {}
            (Some(Button::A), None) => {
                console.play(Tune::Move);
                picker = Some(0);
            }
            (Some(Button::A), Some(index)) => {
                console.play(Tune::BoxCall);
                race.call_box(Some(PIT_TYRES[index]));
                picker = None;
            }
            (Some(Button::B), Some(_)) => {
                console.play(Tune::Back);
                picker = None;
            }
            (Some(Button::B), None) => {
                if race.player().box_call().is_some() {
                    console.play(Tune::Cancel);
                }
                race.call_box(None);
            }
            (Some(Button::Left), Some(index)) => {
                console.play(Tune::Move);
                picker = Some(cycle(index, -1, PIT_TYRES.len()));
            }
            (Some(Button::Right), Some(index)) => {
                console.play(Tune::Move);
                picker = Some(cycle(index, 1, PIT_TYRES.len()));
            }
            _ => {}
        }

        if !paused && Instant::now() >= next_lap {
            // Remember how things stood, run the lap, then compare.
            let before = snapshot(&race);
            let old_position = race.player_position();
            let had_safety_car = race.safety_car > 0;
            let had_forecast = race.forecast().is_some();
            let had_box_call = race.player().box_call().is_some();
            race.run_lap();
            next_lap = Instant::now() + lap_length;
            lap_at = Instant::now();

            // A car whose tyres are no older than before has pitted: flash it in its new tyre's colour.
            // Your own row flashes green for a place gained and red for a place lost.
            let position = race.player_position();
            let mut flashes = Vec::new();
            for car in &race.cars {
                let old = before.iter().find(|spot| spot.code == car.code).unwrap();
                if car.age <= old.age {
                    flashes.push((car.code, tyre_colour(car.tyre)));
                } else if car.player && position < old_position {
                    flashes.push((car.code, GREEN));
                } else if car.player && position > old_position {
                    flashes.push((car.code, RED));
                }
            }
            motion.old = before;
            motion.flashes = flashes;

            // One tune per lap at most: the most important thing that happened.
            let player = race.player();
            if race.finished() {
                // The flag tune plays below.
            } else if race.safety_car > 0 && !had_safety_car {
                console.play(Tune::SafetyCar);
            } else if race.safety_car == 0 && had_safety_car {
                console.play(Tune::Green);
            } else if race.forecast().is_some() && !had_forecast {
                console.play(Tune::Rain);
            } else if had_box_call && player.box_call().is_none() {
                console.play(Tune::Stop);
            } else if player.age == player.tyre.cliff() + 1 {
                console.play(Tune::Cliff);
            } else if position < old_position {
                console.play(Tune::Gain);
            } else if position > old_position {
                console.play(Tune::Loss);
            }

            let yours = race.player().last_lap;
            for car in &race.cars {
                race_best = race_best.min(car.last_lap);
            }
            lap_colour = if yours <= race_best {
                PURPLE
            } else if yours < your_best {
                GREEN
            } else {
                WHITE
            };
            your_best = your_best.min(yours);
        }
    }

    // Count the race in the records. A disqualified race counts, but not as a win or podium.
    console.save.races += 1;
    if race.player().legal() {
        if race.player_position() == 1 {
            console.save.wins += 1;
        }
        if race.player_position() <= 3 {
            console.save.podiums += 1;
        }
    }
    console.save.store();
    let won = race.player().legal() && race.player_position() == 1;
    console.play(if won { Tune::Win } else { Tune::Flag });

    loop {
        draw_finish(console, &race);
        console.show();
        match console.read_button(Duration::from_secs(1)) {
            Some(Button::A) => {
                console.play(Tune::Select);
                return true;
            }
            Some(Button::B) | Some(Button::Select) => {
                console.play(Tune::Back);
                return false;
            }
            _ => {}
        }
    }
}

fn draw_finish(console: &mut Console, race: &Race) {
    console.clear(console.ground(race.wet));
    console.text(LEFT, 8, &format!("FINISH   {} laps", race.laps), 2, WHITE);
    // A chequered strip where the lap ticks were.
    for i in 0..(SCREEN_W - 2 * LEFT) / 8 {
        let top = if i % 2 == 0 { WHITE } else { Color::RGB(16, 16, 16) };
        let bottom = if i % 2 == 0 { Color::RGB(16, 16, 16) } else { WHITE };
        console.rect(LEFT + i * 8, 30, 8, 8, top);
        console.rect(LEFT + i * 8, 38, 8, 8, bottom);
    }
    draw_tower(console, &race.cars, &Motion::still());
    if race.player().legal() {
        console.text(356, 64, &format!("P{}", race.player_position()), 12, console.accent());
        console.text(356, 176, &format!("of {}", race.cars.len()), 3, WHITE);
    } else {
        console.text(356, 64, "DSQ", 10, RED);
        console.text(356, 160, "Only one", 2, WHITE);
        console.text(356, 180, "compound used.", 2, WHITE);
    }
    console.text(LEFT, 460, "A race again   B menu", 2, GREY);
}

fn main() {
    let mut console = Console::start();
    let mut setup = Setup::default();
    let mut animate = true; // the start lights on the title run once, at launch
    loop {
        let choice = title_screen(&mut console, animate);
        animate = false;
        match choice {
            MenuChoice::Race => {
                if setup_screen(&mut console, &mut setup) {
                    // Keep racing with the same setup until the player goes back to the menu.
                    while race_screen(&mut console, &setup) {}
                }
            }
            MenuChoice::Settings => settings_screen(&mut console),
            MenuChoice::Help => help_screen(&mut console),
            MenuChoice::Quit => return,
        }
    }
}

// Draws screens with no display attached and saves them in target/ as .bmp files,
// so the layout can be checked without a Flip. Run with: cargo test
#[cfg(test)]
fn save_screen(console: &mut Console, name: &str) {
    let format = sdl2::pixels::PixelFormatEnum::RGB24;
    let (w, h) = (SCREEN_W as u32, SCREEN_H as u32);
    let mut pixels = console.canvas.read_pixels(None, format).unwrap();
    let picture = sdl2::surface::Surface::from_data(&mut pixels, w, h, w * 3, format).unwrap();
    picture.save_bmp(format!("target/{name}.bmp")).unwrap();
}

#[test]
fn screens_draw_without_a_display() {
    // SAFETY: the test sets this before any other thread exists.
    unsafe { std::env::set_var("SDL_VIDEODRIVER", "dummy") };
    let mut console = Console::start();
    console.save = Save::default(); // not whatever a save file on this machine says

    draw_title(&mut console, 0, 5);
    save_screen(&mut console, "title");
    draw_setup(&mut console, &Setup::default(), 0);
    save_screen(&mut console, "setup");
    draw_settings(&mut console, 0);
    save_screen(&mut console, "settings");
    draw_help(&mut console);
    save_screen(&mut console, "help");

    // A dry race, mid stint, with the tyre picker open.
    let mut race = Race::new(&Setup::default(), 7);
    for _ in 0..8 {
        race.run_lap();
    }
    race.call_box(Some(Tyre::Medium));
    draw_race(&mut console, &race, &Motion::still(), Some(1), false, 0.6, GREEN);
    save_screen(&mut console, "race");

    // The same lap in every theme.
    for i in 0..THEMES.len() {
        console.save.theme = i;
        draw_race(&mut console, &race, &Motion::still(), None, false, 0.6, PURPLE);
        save_screen(&mut console, &format!("theme-{}", THEMES[i].name));
    }
    console.save.theme = 0;

    // Keep trying seeds until a race has a safety car lap, then draw that lap.
    let mut seed = 1;
    let safety_car_race = loop {
        let mut race = Race::new(&Setup::default(), seed);
        while !race.finished() && race.safety_car == 0 {
            race.run_lap();
        }
        if race.safety_car > 0 {
            break race;
        }
        seed += 1;
    };
    draw_race(&mut console, &safety_car_race, &Motion::still(), None, false, 0.3, WHITE);
    save_screen(&mut console, "safety-car");

    // Half way through the motion after a lap in which some cars change places.
    let mut moving = Race::new(&Setup::default(), 7);
    let mut motion = Motion::still();
    for _ in 0..12 {
        motion.old = snapshot(&moving);
        moving.run_lap();
    }
    motion.flashes = vec![("YOU", GREEN)];
    motion.slide = ease(0.5);
    motion.flash = 0.8;
    draw_race(&mut console, &moving, &motion, None, false, 0.1, WHITE);
    save_screen(&mut console, "motion");

    // Run that race to the end for the finish screen.
    let mut finished = safety_car_race;
    while !finished.finished() {
        finished.run_lap();
    }
    draw_finish(&mut console, &finished);
    save_screen(&mut console, "finish");
}
