// Pit Wall, Flip smoke test. This is not the game yet.
// It answers three questions on the real device before the screens are ported:
//   1. Does SDL2 open the 640x480 screen the right way up?
//   2. How do the Flip's buttons reach us (controller map, raw joystick, or keys)?
//   3. Does the cross-compiled binary load against spruce's libraries?
// Everything it learns is also printed, and spruce saves that to Saves/spruce/port.log.
// It closes on Select, Esc, or by itself after 60 seconds.

mod font;
#[allow(dead_code)] // the race is not wired to the screen until the smoke test passes
mod race;

use sdl2::controller::Button as PadButton;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;
use std::time::{Duration, Instant};

const SCREEN_W: u32 = 640;
const SCREEN_H: u32 = 480;
const SCALE: u32 = 2; // one font pixel is drawn as SCALE x SCALE screen pixels
const CELL: u32 = 8 * SCALE; // size of one character cell, so the grid is 40 x 30
const TEST_SECONDS: u64 = 60;

const WHITE: Color = Color::RGB(235, 235, 235);
const GREY: Color = Color::RGB(130, 130, 130);
const RED: Color = Color::RGB(230, 60, 50); // soft
const YELLOW: Color = Color::RGB(240, 200, 40); // medium, safety car
const GREEN: Color = Color::RGB(70, 200, 90); // inter

// Draw text on the character grid. `col` and `row` count cells, not pixels.
fn draw_text(canvas: &mut Canvas<Window>, col: u32, row: u32, text: &str, colour: Color) {
    canvas.set_draw_color(colour);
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
                        canvas.fill_rect(Rect::new(px, py, SCALE, SCALE)).unwrap();
                    }
                }
            }
        }
        x += CELL;
    }
}

fn main() {
    let sdl = sdl2::init().unwrap();
    let video = sdl.video().unwrap();
    let joysticks = sdl.joystick().unwrap();
    let pads = sdl.game_controller().unwrap();

    let window = video.window("Pit Wall", SCREEN_W, SCREEN_H).build().unwrap();
    let mut canvas = window.into_canvas().build().unwrap();
    let mut events = sdl.event_pump().unwrap();

    let driver = video.current_video_driver();
    let (out_w, out_h) = canvas.output_size().unwrap();
    let screen = format!("Video {driver}, drawing {out_w}x{out_h}");
    println!("{screen}");

    // Open every joystick. The opened handles must stay alive or the events stop.
    let mut open_pads = Vec::new();
    let mut open_joysticks = Vec::new();
    let mut device = String::from("No joystick found");
    for i in 0..joysticks.num_joysticks().unwrap() {
        if pads.is_game_controller(i) {
            let pad = pads.open(i).unwrap();
            device = format!("Pad: {}", pad.name());
            println!("{device}\nmapping: {}", pad.mapping());
            open_pads.push(pad);
        } else {
            let joystick = joysticks.open(i).unwrap();
            device = format!("Raw: {}", joystick.name());
            println!("{device}\nguid: {}", joystick.guid());
            open_joysticks.push(joystick);
        }
    }

    let mut last_pad = String::from("-");
    let mut last_raw = String::from("-");
    let mut last_key = String::from("-");
    let end = Instant::now() + Duration::from_secs(TEST_SECONDS);

    'running: while Instant::now() < end {
        // Wait a little for an event so the countdown still redraws when nothing is pressed.
        if let Some(event) = events.wait_event_timeout(200) {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown { keycode: Some(key), .. } => {
                    last_key = format!("{key:?}");
                    println!("key {last_key}");
                    if key == Keycode::Escape {
                        break 'running;
                    }
                }
                Event::ControllerButtonDown { button, .. } => {
                    last_pad = format!("{button:?}");
                    println!("pad {last_pad}");
                    if button == PadButton::Back {
                        break 'running;
                    }
                }
                Event::JoyButtonDown { button_idx, .. } => {
                    last_raw = format!("button {button_idx}");
                    println!("raw {last_raw}");
                }
                Event::JoyHatMotion { hat_idx, state, .. } => {
                    last_raw = format!("hat {hat_idx} {state:?}");
                    println!("raw {last_raw}");
                }
                Event::JoyAxisMotion { axis_idx, value, .. } => {
                    // Ignore the small values a resting stick sends.
                    if value.abs() > 16000 {
                        last_raw = format!("axis {axis_idx} {value}");
                        println!("raw {last_raw}");
                    }
                }
                _ => {}
            }
        }

        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
        // A border on the outermost pixels: all four sides must be visible on the Flip.
        canvas.set_draw_color(GREEN);
        canvas.draw_rect(Rect::new(0, 0, SCREEN_W, SCREEN_H)).unwrap();

        draw_text(&mut canvas, 2, 2, "PIT WALL  smoke test", WHITE);
        draw_text(&mut canvas, 2, 4, &screen, GREY);
        draw_text(&mut canvas, 2, 5, &device, GREY);
        draw_text(&mut canvas, 2, 8, "Press every button once.", WHITE);
        draw_text(&mut canvas, 2, 10, &format!("Pad button: {last_pad}"), YELLOW);
        draw_text(&mut canvas, 2, 11, &format!("Raw input:  {last_raw}"), YELLOW);
        draw_text(&mut canvas, 2, 12, &format!("Key:        {last_key}"), YELLOW);
        draw_text(&mut canvas, 2, 15, "S", RED);
        draw_text(&mut canvas, 4, 15, "M", YELLOW);
        draw_text(&mut canvas, 6, 15, "H", WHITE);
        draw_text(&mut canvas, 8, 15, "I", GREEN);
        draw_text(&mut canvas, 11, 15, "tyre colours", GREY);
        draw_text(&mut canvas, 0, 18, "0123456789012345678901234567890123456789", GREY);
        let left = end.saturating_duration_since(Instant::now()).as_secs();
        draw_text(&mut canvas, 2, 27, &format!("Select or Esc quits. Closing in {left}s"), WHITE);
        canvas.present();
    }
    println!("smoke test finished");
}
