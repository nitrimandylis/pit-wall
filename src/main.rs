// Pit Wall: you are the strategist. You only see the timing screen.
// Each lap: press Enter to stay out, or type s, m or h to box for soft, medium or hard tyres.
// Rule: you must use at least two different compounds, or you are disqualified.

use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

const LAPS: u32 = 25;
const PIT_LOSS: f64 = 20.0; // seconds lost driving through the pit lane
const BASE_LAP: f64 = 90.0; // lap time of the fastest car on fresh softs

#[derive(Clone, Copy, PartialEq)]
enum Tyre {
    Soft,
    Medium,
    Hard,
}

impl Tyre {
    fn letter(self) -> char {
        match self {
            Tyre::Soft => 'S',
            Tyre::Medium => 'M',
            Tyre::Hard => 'H',
        }
    }

    // Seconds per lap slower than a fresh soft.
    fn pace(self) -> f64 {
        match self {
            Tyre::Soft => 0.0,
            Tyre::Medium => 0.6,
            Tyre::Hard => 1.2,
        }
    }

    // Seconds lost per lap for every lap the tyre has done.
    fn wear(self) -> f64 {
        match self {
            Tyre::Soft => 0.10,
            Tyre::Medium => 0.06,
            Tyre::Hard => 0.03,
        }
    }

    // After this many laps the tyre falls off a cliff.
    fn cliff(self) -> u32 {
        match self {
            Tyre::Soft => 8,
            Tyre::Medium => 14,
            Tyre::Hard => 22,
        }
    }
}

fn lap_time(skill: f64, tyre: Tyre, age: u32, noise: f64) -> f64 {
    let mut time = BASE_LAP + skill + tyre.pace() + tyre.wear() * age as f64 + noise;
    if age > tyre.cliff() {
        time += 1.5 * (age - tyre.cliff()) as f64;
    }
    time
}

// A small random number generator (xorshift), so the game needs no extra crates.
struct Rng {
    state: u64,
}

impl Rng {
    fn new() -> Rng {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        Rng { state: nanos | 1 } // the state must never be 0
    }

    fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    // A random decimal between low and high.
    fn between(&mut self, low: f64, high: f64) -> f64 {
        let fraction = (self.next() % 1_000_000) as f64 / 1_000_000.0;
        low + fraction * (high - low)
    }
}

struct Car {
    code: &'static str,
    player: bool,
    skill: f64, // seconds per lap slower than the best driver
    total: f64, // race time so far
    last_lap: f64,
    tyre: Tyre,
    age: u32,
    used: Vec<Tyre>,
    plan_lap: u32, // computer cars: the lap they box on
    plan_tyre: Tyre,
}

fn print_table(cars: &[Car], laps_done: u32) {
    println!();
    println!("Lap {laps_done}/{LAPS}");
    println!(" P  CAR  GAP      TYRE");
    let leader = cars[0].total;
    for (i, car) in cars.iter().enumerate() {
        let gap = if i == 0 {
            String::from("leader")
        } else {
            format!("+{:.1}", car.total - leader)
        };
        let marker = if car.player { "  <- you" } else { "" };
        println!("{:>2}  {}  {:<7}  {} {:>2}{}", i + 1, car.code, gap, car.tyre.letter(), car.age, marker);
    }
}

fn ask_player() -> Option<Tyre> {
    print!("[Enter] stay out, or box for s/m/h: ");
    io::stdout().flush().unwrap();
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    match line.trim() {
        "s" => Some(Tyre::Soft),
        "m" => Some(Tyre::Medium),
        "h" => Some(Tyre::Hard),
        _ => None,
    }
}

fn main() {
    let mut rng = Rng::new();

    let codes = ["VAL", "KOR", "ODE", "BRA", "YOU", "MIK"];
    let mut cars = Vec::new();
    for (slot, code) in codes.iter().enumerate() {
        let player = *code == "YOU";
        let plan_tyre = if rng.between(0.0, 1.0) < 0.5 { Tyre::Medium } else { Tyre::Hard };
        cars.push(Car {
            code,
            player,
            skill: if player { 0.2 } else { rng.between(0.0, 0.4) },
            total: slot as f64 * 0.4, // grid gaps at the start
            last_lap: 0.0,
            tyre: Tyre::Soft,
            age: 0,
            used: vec![Tyre::Soft],
            plan_lap: rng.between(7.0, 14.0) as u32,
            plan_tyre,
        });
    }

    println!("PIT WALL. {LAPS} laps, pit stop costs {PIT_LOSS:.0}s, use two compounds.");

    for lap in 1..=LAPS {
        print_table(&cars, lap - 1);
        for car in &cars {
            if car.player && lap > 1 {
                println!("Your last lap: {:.2}s", car.last_lap);
            }
        }
        let player_choice = ask_player();

        for car in cars.iter_mut() {
            let new_tyre = if car.player {
                player_choice
            } else if lap == car.plan_lap {
                Some(car.plan_tyre)
            } else {
                None
            };

            if let Some(tyre) = new_tyre {
                car.total += PIT_LOSS;
                car.tyre = tyre;
                car.age = 0;
                if !car.used.contains(&tyre) {
                    car.used.push(tyre);
                }
                if car.player {
                    println!("Boxing for {}.", tyre.letter());
                }
            }

            let noise = rng.between(-0.3, 0.3);
            car.last_lap = lap_time(car.skill, car.tyre, car.age, noise);
            car.total += car.last_lap;
            car.age += 1;
        }

        cars.sort_by(|a, b| a.total.total_cmp(&b.total));
    }

    print_table(&cars, LAPS);
    println!();
    for (i, car) in cars.iter().enumerate() {
        if car.player {
            if car.used.len() < 2 {
                println!("Disqualified: you only used one compound.");
            } else {
                println!("You finished P{} of {}.", i + 1, cars.len());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tyres_behave() {
        // Fresh softs are fastest, fresh hards slowest.
        assert!(lap_time(0.0, Tyre::Soft, 0, 0.0) < lap_time(0.0, Tyre::Hard, 0, 0.0));
        // Past the cliff, a soft loses 1.5s per extra lap on top of normal wear.
        let before = lap_time(0.0, Tyre::Soft, 8, 0.0);
        let after = lap_time(0.0, Tyre::Soft, 9, 0.0);
        assert!((after - before - 1.6).abs() < 1e-9);
    }
}
