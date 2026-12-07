// Sound: short tunes made of square-wave beeps. The game computes the samples
// itself and hands them to SDL, so there are no sound files.

use sdl2::audio::{AudioQueue, AudioSpecDesired};

const RATE: i32 = 22050; // samples per second
const VOLUME: f64 = 5000.0; // loudest sample value, out of 32767

#[derive(Clone, Copy)]
pub enum Tune {
    Light,     // one start light comes on
    Go,        // lights out
    Move,      // moving through a menu or the tyre picker
    Select,    // choosing something in a menu
    Back,      // leaving a menu or the tyre picker
    BoxCall,   // box call confirmed
    Cancel,    // box call cancelled
    Stop,      // your pit stop is done
    Gain,      // you gained a place
    Loss,      // you lost a place
    SafetyCar, // safety car deployed
    Green,     // safety car in
    Rain,      // rain on the radar
    Cliff,     // your tyre is past its cliff
    Flag,      // chequered flag
    Win,       // chequered flag, and you won
}

// A tune is a list of notes: (pitch in Hz, length in milliseconds). A pitch of 0 is a rest.
fn notes(tune: Tune) -> &'static [(f64, u32)] {
    match tune {
        Tune::Light => &[(440.0, 120)],
        Tune::Go => &[(880.0, 350)],
        Tune::Move => &[(660.0, 20)],
        Tune::Select => &[(880.0, 40), (1320.0, 60)],
        Tune::Back => &[(660.0, 30), (440.0, 50)],
        Tune::BoxCall => &[(660.0, 70), (990.0, 70), (1320.0, 110)],
        Tune::Cancel => &[(990.0, 70), (660.0, 110)],
        Tune::Stop => &[(523.0, 60), (0.0, 40), (523.0, 60), (784.0, 140)],
        Tune::Gain => &[(784.0, 80), (1175.0, 140)],
        Tune::Loss => &[(587.0, 80), (392.0, 160)],
        Tune::SafetyCar => &[(740.0, 150), (587.0, 150), (740.0, 150), (587.0, 150)],
        Tune::Green => &[(587.0, 100), (880.0, 220)],
        Tune::Rain => &[(1568.0, 40), (0.0, 50), (1319.0, 40), (0.0, 50), (1047.0, 40), (0.0, 50), (880.0, 60)],
        Tune::Cliff => &[(220.0, 120), (0.0, 60), (220.0, 120), (0.0, 60), (220.0, 200)],
        Tune::Flag => &[(784.0, 110), (784.0, 110), (784.0, 110), (1047.0, 330)],
        Tune::Win => &[(523.0, 110), (659.0, 110), (784.0, 110), (1047.0, 160), (784.0, 90), (1047.0, 400)],
    }
}

// Turn notes into samples. A square wave is the loudest value for the first half
// of each cycle and the negative of it for the second half.
// Each note fades a little as it plays, which also avoids a click at its end.
fn samples(notes: &[(f64, u32)]) -> Vec<i16> {
    let mut out = Vec::new();
    for &(pitch, milliseconds) in notes {
        let count = RATE as u32 * milliseconds / 1000;
        for i in 0..count {
            if pitch == 0.0 {
                out.push(0);
                continue;
            }
            let cycles = i as f64 * pitch / RATE as f64; // how many cycles have played so far
            let fade = 1.0 - 0.7 * i as f64 / count as f64;
            let level = if cycles.fract() < 0.5 { VOLUME * fade } else { -VOLUME * fade };
            out.push(level as i16);
        }
    }
    out
}

pub struct Sound {
    queue: Option<AudioQueue<i16>>, // None when no sound device could be opened
}

impl Sound {
    // If the device has no sound or it will not open, the game simply runs silent.
    pub fn start(sdl: &sdl2::Sdl) -> Sound {
        let wanted = AudioSpecDesired { freq: Some(RATE), channels: Some(1), samples: Some(512) };
        let queue = sdl.audio().and_then(|audio| audio.open_queue::<i16, _>(None, &wanted)).ok();
        match &queue {
            Some(queue) => queue.resume(),
            None => println!("no sound device, running silent"),
        }
        Sound { queue }
    }

    // A new tune replaces whatever is still playing, so sounds never pile up late.
    pub fn play(&self, tune: Tune) {
        if let Some(queue) = &self.queue {
            queue.clear();
            let _ = queue.queue_audio(&samples(notes(tune)));
        }
    }
}

#[test]
fn notes_become_the_right_samples() {
    // 100 ms at 22050 samples per second.
    let beep = samples(&[(440.0, 100)]);
    assert_eq!(beep.len(), 2205);
    assert_eq!(beep[0], VOLUME as i16); // starts at full volume, positive half of the cycle
    assert!(beep.iter().all(|&s| (s as f64).abs() <= VOLUME));
    assert!(beep.iter().any(|&s| s < 0)); // and it does swing negative

    let rest = samples(&[(0.0, 10)]);
    assert!(rest.iter().all(|&s| s == 0));
}
