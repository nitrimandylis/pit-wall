// The race simulation. No input or drawing happens here, so the terminal version
// and the Miyoo Flip version can share this file unchanged.

pub const PIT_LOSS: f64 = 20.0; // seconds lost driving through the pit lane
pub const SC_PIT_LOSS: f64 = 10.0; // the field is slow behind the safety car, so a stop costs less
const BASE_LAP: f64 = 90.0; // lap time of the fastest car on fresh softs, dry track
const SC_LAP: f64 = 115.0; // lap time behind the safety car
const SC_LENGTH: u32 = 3; // laps the safety car stays out
const MESSAGES_KEPT: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tyre {
    Soft,
    Medium,
    Hard,
    Inter,
}

// The tyres you can box for, in the order the picker shows them.
pub const PIT_TYRES: [Tyre; 4] = [Tyre::Soft, Tyre::Medium, Tyre::Hard, Tyre::Inter];

impl Tyre {
    pub fn letter(self) -> char {
        match self {
            Tyre::Soft => 'S',
            Tyre::Medium => 'M',
            Tyre::Hard => 'H',
            Tyre::Inter => 'I',
        }
    }

    pub fn is_slick(self) -> bool {
        self != Tyre::Inter
    }

    // Seconds per lap slower than a fresh soft on a dry track.
    fn pace(self) -> f64 {
        match self {
            Tyre::Soft => 0.0,
            Tyre::Medium => 0.6,
            Tyre::Hard => 1.2,
            Tyre::Inter => 0.0, // its real cost comes from the weather, see lap_time
        }
    }

    // Seconds lost per lap for every lap the tyre has done.
    fn wear(self) -> f64 {
        match self {
            Tyre::Soft => 0.10,
            Tyre::Medium => 0.06,
            Tyre::Hard => 0.03,
            Tyre::Inter => 0.08,
        }
    }

    // After this many laps the tyre falls off a cliff.
    pub fn cliff(self) -> u32 {
        match self {
            Tyre::Soft => 8,
            Tyre::Medium => 14,
            Tyre::Hard => 22,
            Tyre::Inter => 12,
        }
    }
}

// `wet` goes from 0.0 (dry) to 1.0 (soaked).
pub fn lap_time(skill: f64, tyre: Tyre, age: u32, wet: f64, noise: f64) -> f64 {
    let mut time = BASE_LAP + skill + tyre.pace() + tyre.wear() * age as f64 + noise;
    if age > tyre.cliff() {
        time += 1.5 * (age - tyre.cliff()) as f64;
    }
    if tyre.is_slick() {
        time += 10.0 * wet; // slicks slide on a wet track
    } else {
        time += 4.0 * (1.0 - wet); // inters overheat on a dry track
    }
    time
}

// A small random number generator (xorshift), so the game needs no extra crates.
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed | 1 } // the state must never be 0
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

#[derive(Clone, Copy, PartialEq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Normal => "Normal",
            Difficulty::Hard => "Hard",
        }
    }

    // The range of rival skill. You have skill 0.2; lower is faster.
    fn rival_skill(self) -> (f64, f64) {
        match self {
            Difficulty::Easy => (0.4, 0.8),
            Difficulty::Normal => (0.0, 0.4),
            Difficulty::Hard => (-0.2, 0.2),
        }
    }
}

pub struct Setup {
    pub laps: u32,
    pub difficulty: Difficulty,
    pub start_tyre: Tyre,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup {
            laps: 25,
            difficulty: Difficulty::Normal,
            start_tyre: Tyre::Soft,
        }
    }
}

pub struct Car {
    pub code: &'static str,
    pub player: bool,
    skill: f64, // seconds per lap slower than the best possible driver
    pub total: f64, // race time so far
    prev_total: f64, // race time before the last lap
    pub last_lap: f64,
    pub tyre: Tyre,
    pub age: u32,
    used: Vec<Tyre>,
    pitted_last_lap: bool,
    margin: i32, // rivals: stop this many laps before the cliff (negative = after it)
    box_call: Option<Tyre>, // player: the tyre to fit at the next stop
}

impl Car {
    // The rule: use two different dry compounds, unless you raced on inters.
    pub fn legal(&self) -> bool {
        if self.used.contains(&Tyre::Inter) {
            return true;
        }
        self.used.len() >= 2
    }

    pub fn box_call(&self) -> Option<Tyre> {
        self.box_call
    }
}

pub struct Race {
    pub laps: u32,
    pub lap: u32, // laps completed
    pub cars: Vec<Car>, // always in race order
    pub wet: f64,
    pub safety_car: u32, // safety car laps left, 0 = no safety car
    safety_car_used: bool,
    rain_start: u32, // first wet lap, 0 = no rain this race
    rain_end: u32,
    pub messages: Vec<String>,
    rng: Rng,
}

impl Race {
    pub fn new(setup: &Setup, seed: u64) -> Race {
        let mut rng = Rng::new(seed);
        let codes = ["VAL", "KOR", "ODE", "BRA", "YOU", "MIK"];
        let (fastest, slowest) = setup.difficulty.rival_skill();

        let mut cars = Vec::new();
        for (slot, code) in codes.iter().enumerate() {
            let player = *code == "YOU";
            let rival_tyre = if rng.between(0.0, 1.0) < 0.3 { Tyre::Medium } else { Tyre::Soft };
            let tyre = if player { setup.start_tyre } else { rival_tyre };
            cars.push(Car {
                code,
                player,
                skill: if player { 0.2 } else { rng.between(fastest, slowest) },
                total: slot as f64 * 0.4, // grid gaps at the start
                prev_total: 0.0,
                last_lap: 0.0,
                tyre,
                age: 0,
                used: vec![tyre],
                pitted_last_lap: false,
                margin: rng.between(-2.0, 1.0).round() as i32,
                box_call: None,
            });
        }

        // 4 races in 10 get a shower somewhere in the middle.
        let mut rain_start = 0;
        let mut rain_end = 0;
        if rng.between(0.0, 1.0) < 0.4 {
            let laps = setup.laps as f64;
            rain_start = rng.between(laps * 0.3, laps * 0.7) as u32;
            rain_start = rain_start.max(2);
            rain_end = rain_start + rng.between(4.0, 9.0) as u32;
        }

        Race {
            laps: setup.laps,
            lap: 0,
            cars,
            wet: 0.0,
            safety_car: 0,
            safety_car_used: false,
            rain_start,
            rain_end,
            messages: Vec::new(),
            rng,
        }
    }

    pub fn finished(&self) -> bool {
        self.lap >= self.laps
    }

    pub fn player(&self) -> &Car {
        self.cars.iter().find(|car| car.player).unwrap()
    }

    pub fn player_position(&self) -> usize {
        self.cars.iter().position(|car| car.player).unwrap() + 1
    }

    // Call the player in at the end of this lap, or cancel the call with None.
    pub fn call_box(&mut self, tyre: Option<Tyre>) {
        for car in self.cars.iter_mut() {
            if car.player {
                car.box_call = tyre;
            }
        }
    }

    // Laps until the rain arrives, if the radar can see it (4 laps ahead).
    pub fn forecast(&self) -> Option<u32> {
        let next_lap = self.lap + 1;
        if self.rain_start > next_lap && self.rain_start - next_lap <= 4 {
            return Some(self.rain_start - self.lap);
        }
        None
    }

    pub fn run_lap(&mut self) {
        let lap_number = self.lap + 1;
        let laps_left = self.laps - lap_number + 1; // counting this one
        let mut news = Vec::new();

        // 1. Every car decides whether to stop, knowing only what the player can see.
        let mut choices = Vec::new();
        for i in 0..self.cars.len() {
            if self.cars[i].player {
                choices.push(self.cars[i].box_call);
            } else {
                choices.push(self.rival_choice(i, laps_left));
            }
        }

        // 2. Weather.
        let raining = self.rain_start > 0 && lap_number >= self.rain_start && lap_number < self.rain_end;
        if raining {
            if lap_number == self.rain_start {
                news.push(String::from("Rain is falling."));
            }
            self.wet = (self.wet + 0.25).min(1.0);
        } else {
            if self.rain_start > 0 && lap_number == self.rain_end {
                news.push(String::from("Rain has stopped. Track drying."));
            }
            self.wet = (self.wet - 0.15).max(0.0);
        }

        // 3. Maybe a crash brings out the safety car (once per race, not at the very start or end).
        let can_deploy = !self.safety_car_used && lap_number >= 3 && laps_left > SC_LENGTH;
        if can_deploy && self.rng.between(0.0, 1.0) < 0.035 {
            self.safety_car = SC_LENGTH;
            self.safety_car_used = true;
            news.push(String::from("SAFETY CAR deployed."));
        }

        // 4. Run the lap.
        for (i, car) in self.cars.iter_mut().enumerate() {
            car.prev_total = car.total;
            car.pitted_last_lap = false;

            if let Some(tyre) = choices[i] {
                car.total += if self.safety_car > 0 { SC_PIT_LOSS } else { PIT_LOSS };
                car.tyre = tyre;
                car.age = 0;
                car.box_call = None;
                car.pitted_last_lap = true;
                if !car.used.contains(&tyre) {
                    car.used.push(tyre);
                }
                news.push(format!("{} boxed for {}.", car.code, tyre.letter()));
            }

            if self.safety_car > 0 {
                car.last_lap = SC_LAP;
            } else {
                let noise = self.rng.between(-0.3, 0.3);
                car.last_lap = lap_time(car.skill, car.tyre, car.age, self.wet, noise);
            }
            car.total += car.last_lap;
            car.age += 1;
        }
        self.cars.sort_by(|a, b| a.total.total_cmp(&b.total));

        // 5. Behind the safety car the field closes up, but nobody can pass.
        if self.safety_car > 0 {
            let mut gaps = Vec::new();
            for i in 1..self.cars.len() {
                gaps.push(self.cars[i].total - self.cars[i - 1].total);
            }
            for i in 1..self.cars.len() {
                let gap = gaps[i - 1];
                let closed = (gap * 0.4).max(0.6).min(gap);
                self.cars[i].total = self.cars[i - 1].total + closed;
            }
            self.safety_car -= 1;
            if self.safety_car == 0 {
                news.push(String::from("Safety car in. Green flag."));
            }
        }

        self.lap = lap_number;
        for line in news {
            self.messages.push(format!("L{lap_number}  {line}"));
        }
        while self.messages.len() > MESSAGES_KEPT {
            self.messages.remove(0);
        }
    }

    // How a rival strategist thinks. Returns the tyre to box for, or None to stay out.
    fn rival_choice(&self, i: usize, laps_left: u32) -> Option<Tyre> {
        let car = &self.cars[i];

        // Weather first: slicks in the wet or inters in the dry are hopeless.
        if car.tyre.is_slick() && self.wet > 0.35 {
            return Some(Tyre::Inter);
        }
        if !car.tyre.is_slick() && self.wet < 0.15 {
            return Some(dry_tyre_for(laps_left, car));
        }
        if !car.tyre.is_slick() {
            return None; // stay on inters while it is wet
        }

        // Last chance to make the two-compound rule.
        if !car.legal() && laps_left <= 3 {
            return Some(dry_tyre_for(laps_left, car));
        }

        // A cheap stop under the safety car, if the tyres have done some work.
        if self.safety_car > 0 && car.age >= 6 && laps_left > 5 {
            return Some(dry_tyre_for(laps_left, car));
        }

        // Cover the undercut: a car that was close behind just pitted.
        if car.age >= 6 && laps_left > 5 {
            for other in &self.cars {
                let was_behind = other.prev_total - car.prev_total;
                if other.pitted_last_lap && was_behind > 0.0 && was_behind < 3.0 {
                    return Some(dry_tyre_for(laps_left, car));
                }
            }
        }

        // Tyres near the cliff.
        if car.age as i32 + car.margin >= car.tyre.cliff() as i32 && laps_left > 2 {
            return Some(dry_tyre_for(laps_left, car));
        }

        None
    }
}

// Seconds a fresh tyre needs to run `laps` laps on a dry track (skill and luck left out).
fn stint_time(tyre: Tyre, laps: u32) -> f64 {
    let mut total = 0.0;
    for age in 0..laps {
        total += lap_time(0.0, tyre, age, 0.0, 0.0);
    }
    total
}

// The dry tyre that gets to the flag quickest, skipping any tyre that would
// leave the car breaking the two-compound rule.
fn dry_tyre_for(laps_left: u32, car: &Car) -> Tyre {
    let mut best = Tyre::Medium;
    let mut best_time = f64::MAX;
    for tyre in [Tyre::Soft, Tyre::Medium, Tyre::Hard] {
        let breaks_rule = !car.legal() && car.used == vec![tyre];
        if breaks_rule {
            continue;
        }
        let time = stint_time(tyre, laps_left);
        if time < best_time {
            best = tyre;
            best_time = time;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tyres_behave() {
        // Fresh softs are fastest on a dry track, fresh hards slowest.
        assert!(lap_time(0.0, Tyre::Soft, 0, 0.0, 0.0) < lap_time(0.0, Tyre::Hard, 0, 0.0, 0.0));
        // Past the cliff, a soft loses 1.5s per extra lap on top of normal wear.
        let before = lap_time(0.0, Tyre::Soft, 8, 0.0, 0.0);
        let after = lap_time(0.0, Tyre::Soft, 9, 0.0, 0.0);
        assert!((after - before - 1.6).abs() < 1e-9);
        // On a soaked track inters beat slicks; on a dry one slicks win.
        assert!(lap_time(0.0, Tyre::Inter, 0, 1.0, 0.0) < lap_time(0.0, Tyre::Soft, 0, 1.0, 0.0));
        assert!(lap_time(0.0, Tyre::Soft, 0, 0.0, 0.0) < lap_time(0.0, Tyre::Inter, 0, 0.0, 0.0));
    }

    #[test]
    fn rivals_always_finish_legal() {
        for seed in 1..500 {
            let mut race = Race::new(&Setup::default(), seed);
            while !race.finished() {
                race.run_lap();
            }
            for car in &race.cars {
                if !car.player {
                    assert!(car.legal(), "seed {seed}: {} broke the tyre rule", car.code);
                }
            }
        }
    }
}
