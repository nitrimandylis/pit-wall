// Pit Wall, terminal version. You are the strategist and only see the timing screen.
// Laps tick by on their own. The keys stand in for the Miyoo Flip buttons:
//   arrows = D-pad, Enter or Space = A, Backspace or Esc = B, P = Start, Q = quit.
// All race logic lives in race.rs; this file only reads buttons and draws text.

mod race;

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{execute, queue, style::Print};
use race::{Difficulty, PIT_LOSS, PIT_TYRES, Race, SC_PIT_LOSS, Setup, Tyre};
use std::io::{Write, stdout};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const LAP_SECONDS: f64 = 2.0;

enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    Start,
    Quit,
}

// Puts the terminal into game mode, and back to normal when the game ends.
struct Screen;

impl Screen {
    fn start() -> Screen {
        terminal::enable_raw_mode().unwrap();
        execute!(stdout(), EnterAlternateScreen, Hide).unwrap();
        Screen
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        execute!(stdout(), LeaveAlternateScreen, Show).unwrap();
        terminal::disable_raw_mode().unwrap();
    }
}

// Wait up to `timeout` for a button press.
fn read_button(timeout: Duration) -> Option<Button> {
    if !event::poll(timeout).unwrap() {
        return None;
    }
    let Event::Key(key) = event::read().unwrap() else {
        return None;
    };
    if key.kind != KeyEventKind::Press {
        return None;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Some(Button::Quit);
    }
    match key.code {
        KeyCode::Up => Some(Button::Up),
        KeyCode::Down => Some(Button::Down),
        KeyCode::Left => Some(Button::Left),
        KeyCode::Right => Some(Button::Right),
        KeyCode::Enter | KeyCode::Char(' ') => Some(Button::A),
        KeyCode::Backspace | KeyCode::Esc => Some(Button::B),
        KeyCode::Char('p') => Some(Button::Start),
        KeyCode::Char('q') => Some(Button::Quit),
        _ => None,
    }
}

fn draw(lines: &[String]) {
    let mut out = stdout();
    queue!(out, Clear(ClearType::All), MoveTo(0, 0)).unwrap();
    for line in lines {
        // Raw mode needs \r to go back to the start of the line.
        queue!(out, Print(line), Print("\r\n")).unwrap();
    }
    out.flush().unwrap();
}

// Show a choice as "< value >" and mark the selected row.
fn setup_row(selected: bool, label: &str, value: &str) -> String {
    let marker = if selected { ">" } else { " " };
    format!("{marker} {label:<14} < {value} >")
}

// Returns true to start the race, false to quit.
fn setup_screen(setup: &mut Setup) -> bool {
    let lap_options = [15, 25, 40];
    let difficulties = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
    let start_tyres = [Tyre::Soft, Tyre::Medium, Tyre::Hard];
    let mut row = 0;

    loop {
        draw(&[
            String::from("PIT WALL"),
            String::new(),
            setup_row(row == 0, "Race length", &format!("{} laps", setup.laps)),
            setup_row(row == 1, "Rivals", setup.difficulty.name()),
            setup_row(row == 2, "Starting tyre", &setup.start_tyre.letter().to_string()),
            String::new(),
            String::from("Up/Down choose   Left/Right change   A start   Q quit"),
        ]);

        let Some(button) = read_button(Duration::from_secs(60)) else {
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
            Button::Quit => return false,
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

// Move an index one step left or right, wrapping around at the ends.
fn cycle(index: usize, step: i32, length: usize) -> usize {
    let moved = index as i32 + step;
    moved.rem_euclid(length as i32) as usize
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

fn timing_table(race: &Race) -> Vec<String> {
    let mut lines = vec![String::from(" P  CAR  GAP      TYRE")];
    let leader = race.cars[0].total;
    for (i, car) in race.cars.iter().enumerate() {
        let gap = if i == 0 {
            String::from("leader")
        } else {
            format!("+{:.1}", car.total - leader)
        };
        let marker = if car.player { "  <- you" } else { "" };
        lines.push(format!("{:>2}  {}  {:<7}  {} {:>2}{}", i + 1, car.code, gap, car.tyre.letter(), car.age, marker));
    }
    lines
}

fn race_lines(race: &Race, picker: Option<usize>, paused: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let mut header = format!("Lap {}/{}   Track: {}", race.lap, race.laps, track_label(race.wet));
    if race.safety_car > 0 {
        header.push_str("   SAFETY CAR");
    }
    lines.push(header);
    match race.forecast() {
        Some(laps) => lines.push(format!("Radar: rain in about {laps} laps")),
        None => lines.push(String::new()),
    }
    lines.push(String::new());
    lines.extend(timing_table(race));
    lines.push(String::new());

    let player = race.player();
    let mut status = format!("Last lap {:.2}s", player.last_lap);
    if let Some(tyre) = player.box_call() {
        status.push_str(&format!("   BOX BOX for {}", tyre.letter()));
    }
    lines.push(status);
    let laps_left = race.laps - race.lap;
    if !player.legal() && laps_left <= 5 {
        lines.push(String::from("Warning: you still need a second compound."));
    } else {
        lines.push(String::new());
    }

    lines.push(String::new());
    lines.push(String::from("Radio:"));
    for message in &race.messages {
        lines.push(format!("  {message}"));
    }
    for _ in race.messages.len()..4 {
        lines.push(String::new());
    }
    lines.push(String::new());

    if paused {
        lines.push(String::from("PAUSED   Start resume   Q quit"));
    } else if let Some(index) = picker {
        let pit_loss = if race.safety_car > 0 { SC_PIT_LOSS } else { PIT_LOSS };
        let mut choice = String::from("Box for: ");
        for (i, tyre) in PIT_TYRES.iter().enumerate() {
            if i == index {
                choice.push_str(&format!(" [{}]", tyre.letter()));
            } else {
                choice.push_str(&format!("  {} ", tyre.letter()));
            }
        }
        lines.push(format!("{choice}   costs {pit_loss:.0}s   A confirm   B cancel"));
    } else {
        lines.push(String::from("A box   B cancel call   Start pause   Q quit"));
    }
    lines
}

// Returns true to race again, false to quit.
fn race_screen(setup: &Setup) -> bool {
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
    let mut race = Race::new(setup, seed);
    let lap_length = Duration::from_secs_f64(LAP_SECONDS);
    let mut next_lap = Instant::now() + lap_length;
    let mut picker: Option<usize> = None; // the highlighted tyre while choosing
    let mut paused = false;

    while !race.finished() {
        draw(&race_lines(&race, picker, paused));

        let wait = if paused {
            Duration::from_secs(1)
        } else {
            next_lap.saturating_duration_since(Instant::now())
        };
        match (read_button(wait), picker) {
            (Some(Button::Quit), _) => return false,
            (Some(Button::Start), _) => {
                paused = !paused;
                next_lap = Instant::now() + lap_length;
            }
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

    let mut lines = vec![format!("FINISH   {} laps", race.laps), String::new()];
    lines.extend(timing_table(&race));
    lines.push(String::new());
    if race.player().legal() {
        lines.push(format!("You finished P{} of {}.", race.player_position(), race.cars.len()));
    } else {
        lines.push(String::from("Disqualified: you only used one compound."));
    }
    lines.push(String::new());
    lines.push(String::from("A race again   Q quit"));
    draw(&lines);

    loop {
        match read_button(Duration::from_secs(60)) {
            Some(Button::A) => return true,
            Some(Button::Quit) => return false,
            _ => {}
        }
    }
}

fn main() {
    let _screen = Screen::start();
    let mut setup = Setup::default();
    loop {
        if !setup_screen(&mut setup) {
            return;
        }
        if !race_screen(&setup) {
            return;
        }
    }
}
