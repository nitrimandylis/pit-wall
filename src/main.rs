// Pit Wall. You are the strategist and only see the timing screen.
// Laps tick by on their own. One program for the Miyoo Flip and the Mac:
//   Flip: D-pad, A, B, Start, Select.
//   Mac:  arrows, Enter or Space = A, Backspace or Esc = B, P = Start, Q = Select.
// All race logic lives in race.rs; this file only reads buttons and draws text.
// The screen is 640x480, used as a grid of 40 x 30 characters.

mod font;
mod race;

use race::{Car, Difficulty, PIT_LOSS, PIT_TYRES, Race, SC_PIT_LOSS, Setup, Tyre};
use sdl2::controller::{Button as PadButton, GameController};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const LAP_SECONDS: f64 = 2.0;
const SCREEN_W: u32 = 640;
const SCREEN_H: u32 = 480;
const SCALE: u32 = 2; // one font pixel is drawn as SCALE x SCALE screen pixels
const CELL: u32 = 8 * SCALE; // size of one character cell
const LEFT: u32 = 1; // the column where text starts, so nothing touches the screen edge

const BLACK: Color = Color::RGB(0, 0, 0);
const WHITE: Color = Color::RGB(235, 235, 235);
const GREY: Color = Color::RGB(130, 130, 130);
const RED: Color = Color::RGB(230, 60, 50);
const YELLOW: Color = Color::RGB(240, 200, 40);
const GREEN: Color = Color::RGB(70, 200, 90);
const BLUE: Color = Color::RGB(90, 190, 255);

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
}

impl Console {
    fn start() -> Console {
        let sdl = sdl2::init().unwrap();
        let video = sdl.video().unwrap();
        let pad_system = sdl.game_controller().unwrap();
        let window = video.window("Pit Wall", SCREEN_W, SCREEN_H).build().unwrap();
        let canvas = window.into_canvas().build().unwrap();
        let events = sdl.event_pump().unwrap();

        let mut pads = Vec::new();
        for i in 0..pad_system.num_joysticks().unwrap() {
            if pad_system.is_game_controller(i) {
                pads.push(pad_system.open(i).unwrap());
            }
        }
        Console { canvas, events, _pads: pads }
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

    fn clear(&mut self) {
        self.canvas.set_draw_color(BLACK);
        self.canvas.clear();
    }

    fn show(&mut self) {
        self.canvas.present();
    }

    // Draw text on the character grid. `col` and `row` count cells, not pixels.
    fn text(&mut self, col: u32, row: u32, text: &str, colour: Color) {
        self.canvas.set_draw_color(colour);
        let mut x = col * CELL;
        let y = row * CELL;
        for ch in text.bytes() {
            let index = ch.wrapping_sub(font::FIRST_CHAR) as usize;
            // Characters outside the font (anything not plain ASCII) are left blank.
            if index < font::GLYPHS.len() {
                let glyph = font::GLYPHS[index];
                for line in 0..8 {
                    for pixel in 0..8 {
                        if glyph[line as usize] & (1 << pixel) != 0 {
                            let px = (x + pixel * SCALE) as i32;
                            let py = (y + line * SCALE) as i32;
                            self.canvas.fill_rect(Rect::new(px, py, SCALE, SCALE)).unwrap();
                        }
                    }
                }
            }
            x += CELL;
        }
    }

    // A bar across the screen on grid row `row`. `filled` goes from 0.0 to 1.0.
    fn bar(&mut self, row: u32, filled: f64, colour: Color) {
        let full_width = SCREEN_W - 2 * LEFT * CELL;
        let x = (LEFT * CELL) as i32;
        let y = (row * CELL + CELL / 4) as i32;
        self.canvas.set_draw_color(Color::RGB(50, 50, 50));
        self.canvas.fill_rect(Rect::new(x, y, full_width, CELL / 2)).unwrap();
        let width = (full_width as f64 * filled.clamp(0.0, 1.0)) as u32;
        if width > 0 {
            self.canvas.set_draw_color(colour);
            self.canvas.fill_rect(Rect::new(x, y, width, CELL / 2)).unwrap();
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

// Move an index one step left or right, wrapping around at the ends.
fn cycle(index: usize, step: i32, length: usize) -> usize {
    let moved = index as i32 + step;
    moved.rem_euclid(length as i32) as usize
}

// One line of the setup screen: "> Race length    < 25 laps >".
fn setup_row(console: &mut Console, row: u32, selected: bool, label: &str, value: &str) {
    let marker = if selected { ">" } else { " " };
    let colour = if selected { BLUE } else { WHITE };
    console.text(LEFT, row, &format!("{marker} {label:<14} < {value} >"), colour);
}

// Returns true to start the race, false to quit.
fn setup_screen(console: &mut Console, setup: &mut Setup) -> bool {
    let lap_options = [15, 25, 40];
    let difficulties = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
    let start_tyres = [Tyre::Soft, Tyre::Medium, Tyre::Hard];
    let mut row = 0;

    loop {
        console.clear();
        console.text(LEFT, 2, "PIT WALL", WHITE);
        setup_row(console, 6, row == 0, "Race length", &format!("{} laps", setup.laps));
        setup_row(console, 8, row == 1, "Rivals", setup.difficulty.name());
        setup_row(console, 10, row == 2, "Starting tyre", &setup.start_tyre.letter().to_string());
        console.text(LEFT, 26, "Up/Down choose   Left/Right change", GREY);
        console.text(LEFT, 27, "A start   Select quit", GREY);
        console.show();

        let Some(button) = console.read_button(Duration::from_secs(1)) else {
            continue;
        };
        // +1 for Right, -1 for Left, 0 otherwise.
        let step: i32 = match button {
            Button::Up => {
                row = (row + 2) % 3;
                0
            }
            Button::Down => {
                row = (row + 1) % 3;
                0
            }
            Button::Left => -1,
            Button::Right => 1,
            Button::A => return true,
            Button::Select => return false,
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

fn track_label(wet: f64) -> String {
    let name = if wet < 0.05 {
        "dry"
    } else if wet < 0.35 {
        "damp"
    } else {
        "wet"
    };
    format!("{name} ({:.0}% wet)", wet * 100.0)
}

// The timing table, starting at grid row `top`. It uses one row per car plus a header.
fn draw_table(console: &mut Console, top: u32, cars: &[Car]) {
    console.text(LEFT, top, " P  CAR  GAP      TYRE", GREY);
    let leader = cars[0].total;
    for (i, car) in cars.iter().enumerate() {
        let row = top + 1 + i as u32;
        let gap = if i == 0 {
            String::from("leader")
        } else {
            format!("+{:.1}", car.total - leader)
        };
        let colour = if car.player { BLUE } else { WHITE };
        console.text(LEFT, row, &format!("{:>2}  {}  {:<7}", i + 1, car.code, gap), colour);
        // The tyre letter sits under the TYRE heading, in the compound's colour.
        console.text(LEFT + 18, row, &car.tyre.letter().to_string(), tyre_colour(car.tyre));
        console.text(LEFT + 20, row, &format!("{:>2}", car.age), colour);
    }
}

// `lap_progress` is how far the current lap has run, from 0.0 to 1.0.
fn draw_race(console: &mut Console, race: &Race, picker: Option<usize>, paused: bool, lap_progress: f64) {
    console.clear();
    let header = format!("Lap {}/{}   Track: {}", race.lap, race.laps, track_label(race.wet));
    console.text(LEFT, 1, &header, WHITE);
    let bar_colour = if race.safety_car > 0 { YELLOW } else { GREEN };
    console.bar(2, lap_progress, bar_colour);

    if race.safety_car > 0 {
        console.text(LEFT, 4, "SAFETY CAR", YELLOW);
    }
    if let Some(laps) = race.forecast() {
        console.text(LEFT + 12, 4, &format!("Rain in about {laps} laps"), BLUE);
    }

    draw_table(console, 6, &race.cars);

    let player = race.player();
    console.text(LEFT, 14, &format!("Last lap {:.2}s", player.last_lap), WHITE);
    if let Some(tyre) = player.box_call() {
        console.text(LEFT + 19, 14, "BOX BOX for", YELLOW);
        console.text(LEFT + 31, 14, &tyre.letter().to_string(), tyre_colour(tyre));
    }
    let laps_left = race.laps - race.lap;
    if !player.legal() && laps_left <= 5 {
        console.text(LEFT, 15, "Warning: second compound still needed", RED);
    }

    console.text(LEFT, 17, "Radio:", GREY);
    for (i, message) in race.messages.iter().enumerate() {
        console.text(LEFT + 1, 18 + i as u32, message, WHITE);
    }

    if paused {
        console.text(LEFT, 26, "PAUSED", YELLOW);
        console.text(LEFT, 27, "Start resume   Select quit", GREY);
    } else if let Some(index) = picker {
        let pit_loss = if race.safety_car > 0 { SC_PIT_LOSS } else { PIT_LOSS };
        console.text(LEFT, 26, "Box for:", WHITE);
        for (i, tyre) in PIT_TYRES.iter().enumerate() {
            let col = LEFT + 10 + 4 * i as u32;
            if i == index {
                console.text(col, 26, "[ ]", WHITE);
            }
            console.text(col + 1, 26, &tyre.letter().to_string(), tyre_colour(*tyre));
        }
        console.text(LEFT + 27, 26, &format!("costs {pit_loss:.0}s"), WHITE);
        console.text(LEFT, 27, "A confirm   B cancel", GREY);
    } else {
        console.text(LEFT, 27, "A box   B cancel call   Start pause", GREY);
    }
    console.show();
}

// Returns true to race again, false to quit.
fn race_screen(console: &mut Console, setup: &Setup) -> bool {
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
    let mut race = Race::new(setup, seed);
    let lap_length = Duration::from_secs_f64(LAP_SECONDS);
    let frame = Duration::from_millis(50); // redraw this often so the lap bar moves
    let mut next_lap = Instant::now() + lap_length;
    let mut picker: Option<usize> = None; // the highlighted tyre while choosing
    let mut paused = false;

    while !race.finished() {
        let time_left = next_lap.saturating_duration_since(Instant::now());
        let lap_progress = 1.0 - time_left.as_secs_f64() / LAP_SECONDS;
        draw_race(console, &race, picker, paused, if paused { 0.0 } else { lap_progress });

        // Never wait past the end of the lap.
        let wait = if paused { frame } else { frame.min(time_left) };
        match (console.read_button(wait), picker) {
            // Select only quits from the pause screen, so one slip cannot end a race.
            (Some(Button::Select), _) if paused => return false,
            (Some(Button::Start), _) => {
                paused = !paused;
                next_lap = Instant::now() + lap_length;
            }
            _ if paused => {}
            (Some(Button::A), None) => picker = Some(0),
            (Some(Button::A), Some(index)) => {
                race.call_box(Some(PIT_TYRES[index]));
                picker = None;
            }
            (Some(Button::B), Some(_)) => picker = None,
            (Some(Button::B), None) => race.call_box(None),
            (Some(Button::Left), Some(index)) => picker = Some(cycle(index, -1, PIT_TYRES.len())),
            (Some(Button::Right), Some(index)) => picker = Some(cycle(index, 1, PIT_TYRES.len())),
            _ => {}
        }

        if !paused && Instant::now() >= next_lap {
            race.run_lap();
            next_lap = Instant::now() + lap_length;
        }
    }

    loop {
        console.clear();
        console.text(LEFT, 1, &format!("FINISH   {} laps", race.laps), WHITE);
        draw_table(console, 6, &race.cars);
        if race.player().legal() {
            let result = format!("You finished P{} of {}.", race.player_position(), race.cars.len());
            console.text(LEFT, 15, &result, BLUE);
        } else {
            console.text(LEFT, 15, "Disqualified: only one compound used.", RED);
        }
        console.text(LEFT, 27, "A race again   Select quit", GREY);
        console.show();

        match console.read_button(Duration::from_secs(1)) {
            Some(Button::A) => return true,
            Some(Button::Select) => return false,
            _ => {}
        }
    }
}

fn main() {
    let mut console = Console::start();
    let mut setup = Setup::default();
    loop {
        if !setup_screen(&mut console, &mut setup) {
            return;
        }
        if !race_screen(&mut console, &setup) {
            return;
        }
    }
}

// Draws the race screen with no display attached and saves it as target/race.bmp,
// so the layout can be checked without a Flip. Run with: cargo test
#[test]
fn race_screen_draws_without_a_display() {
    // SAFETY: the test sets this before any other thread exists.
    unsafe { std::env::set_var("SDL_VIDEODRIVER", "dummy") };
    let mut console = Console::start();
    let mut race = Race::new(&Setup::default(), 7);
    for _ in 0..8 {
        race.run_lap();
    }
    race.call_box(Some(Tyre::Medium));
    draw_race(&mut console, &race, Some(1), false, 0.6);

    let format = sdl2::pixels::PixelFormatEnum::RGB24;
    let mut pixels = console.canvas.read_pixels(None, format).unwrap();
    let picture = sdl2::surface::Surface::from_data(&mut pixels, SCREEN_W, SCREEN_H, SCREEN_W * 3, format).unwrap();
    picture.save_bmp("target/race.bmp").unwrap();
}
