// Settings and records, kept in a small text file in the game's folder.
// The file is plain "name=number" lines, for example "theme=1". On and off are 1 and 0.

use std::fs;

const FILE: &str = "pitwall-save.txt";

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Save {
    pub theme: usize, // index into THEMES
    pub speed: usize, // index into SPEEDS
    pub sound: bool,
    pub races: u32,   // races finished
    pub wins: u32,
    pub podiums: u32, // finishes in the top three, wins included
}

impl Default for Save {
    fn default() -> Save {
        Save { theme: 0, speed: 1, sound: true, races: 0, wins: 0, podiums: 0 }
    }
}

impl Save {
    // Lines that are missing or broken keep their default value.
    pub fn from_text(text: &str) -> Save {
        let mut save = Save::default();
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=') else {
                continue;
            };
            let Ok(number) = value.trim().parse::<u32>() else {
                continue;
            };
            match name.trim() {
                "theme" => save.theme = number as usize,
                "speed" => save.speed = number as usize,
                "sound" => save.sound = number != 0,
                "races" => save.races = number,
                "wins" => save.wins = number,
                "podiums" => save.podiums = number,
                _ => {}
            }
        }
        save
    }

    pub fn to_text(&self) -> String {
        format!(
            "theme={}\nspeed={}\nsound={}\nraces={}\nwins={}\npodiums={}\n",
            self.theme, self.speed, self.sound as u32, self.races, self.wins, self.podiums
        )
    }

    // No file yet (first launch) gives the defaults.
    pub fn load() -> Save {
        match fs::read_to_string(FILE) {
            Ok(text) => Save::from_text(&text),
            Err(_) => Save::default(),
        }
    }

    // If the file cannot be written the game carries on; only the saved values are lost.
    pub fn store(&self) {
        let _ = fs::write(FILE, self.to_text());
    }
}

#[test]
fn save_survives_a_round_trip_and_bad_lines() {
    let save = Save { theme: 2, speed: 0, sound: false, races: 12, wins: 3, podiums: 7 };
    assert_eq!(Save::from_text(&save.to_text()), save);

    let broken = Save::from_text("theme=1\nnonsense\nwins=many\nraces = 4\n");
    assert_eq!(broken, Save { theme: 1, races: 4, ..Save::default() });
}
