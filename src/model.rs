pub use crate::settings::Settings;
pub const FIELDS: &[&str] = &[
    "Sunflower Field",
    "Dandelion Field",
    "Mushroom Field",
    "Blue Flower Field",
    "Clover Field",
    "Strawberry Field",
    "Spider Field",
    "Bamboo Field",
    "Pineapple Patch",
    "Stump Field",
    "Cactus Field",
    "Pumpkin Patch",
    "Pine Tree Forest",
    "Rose Field",
    "Mountain Top Field",
    "Pepper Patch",
    "Coconut Field",
];
pub const HOMES: &[&str] = &["Home 1", "Home 2", "Home 3", "Home 4", "Home 5", "Home 6"];
pub const LISTS: [&[&str]; 2] = [FIELDS, HOMES];
pub const STEPS: [&str; 4] = ["Walk to Field", "Farm Field", "Walk Home", "Convert Pollen"];

#[derive(Default, Debug, PartialEq)]
pub struct Counters {
    pub pollen: u64,
    pub capacity: u64,
    pub honey: u64,
}
impl Counters {
    pub fn percent(&self) -> u8 {
        if self.capacity == 0 {
            return 0;
        }
        ((self.pollen.min(self.capacity) as u128 * 100) / self.capacity as u128) as u8
    }
}
#[derive(Default)]
pub struct Session {
    pub settings: Settings,
    pub counters: Counters,
    pub panels: Vec<usize>,
    pub running: bool,
    pub paused: bool,
    pub coordinates: Option<[f32; 3]>,
}
impl Session {
    pub fn toggle_panel(&mut self, which: usize) {
        if self.panels.contains(&which) {
            self.panels.retain(|p| *p != which)
        } else {
            self.panels.push(which)
        }
    }
    pub fn available(&self) -> bool {
        self.settings.enabled.contains(&true)
    }
    pub fn toggle_run(&mut self) {
        self.running = self.available() && !self.running;
        self.paused = !self.running;
    }
    pub fn toggle_step(&mut self, i: usize) {
        self.settings.enabled[i] ^= true;
        if !self.available() && self.running {
            self.toggle_run()
        }
    }
    pub fn status(&self) -> &'static str {
        if !self.available() {
            "Select a step"
        } else if self.running {
            "Running"
        } else if self.paused {
            "Paused"
        } else {
            "Ready"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_counters_stay_empty_on_start() {
        let mut session = Session::default();
        session.toggle_run();
        assert_eq!(
            session.counters,
            Counters {
                pollen: 0,
                capacity: 0,
                honey: 0
            }
        );
        assert_eq!(session.counters.percent(), 0);
    }
    #[test]
    fn percentage_is_bounded() {
        let mut counters = Counters {
            pollen: 3,
            capacity: 4,
            honey: 0,
        };
        assert_eq!(counters.percent(), 75);
        counters.pollen = u64::MAX;
        assert_eq!(counters.percent(), 100);
    }
    #[test]
    fn independent_panels() {
        let mut s = Session::default();
        for i in [1, 0, 1] {
            s.toggle_panel(i)
        }
        assert_eq!(s.panels, [0]);
    }
    #[test]
    fn controls() {
        let mut s = Session::default();
        s.toggle_run();
        assert!(s.running);
        s.toggle_run();
        assert_eq!(s.status(), "Paused");
        s.toggle_run();
        for i in 0..4 {
            s.toggle_step(i)
        }
        s.toggle_run();
        assert!(!s.running);
        s.toggle_step(2);
        s.toggle_run();
        assert!(s.running);
    }
}
