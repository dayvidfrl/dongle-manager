pub const PROFILES: [&str; 2] = ["Demo device A", "Demo device B"];

#[derive(Default)]
pub struct Session {
    selected: usize,
    connected: bool,
    activity: Vec<String>,
}

impl Session {
    pub fn select(&mut self, index: usize) -> bool {
        let Some(profile) = PROFILES.get(index).filter(|_| !self.connected) else {
            return false;
        };
        if self.selected != index {
            self.selected = index;
            self.record(format!("Selected {profile}"));
        }
        true
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn connected(&self) -> bool {
        self.connected
    }

    pub fn toggle_connection(&mut self) {
        self.connected = !self.connected;
        let verb = if self.connected {
            "Connected"
        } else {
            "Disconnected"
        };
        self.record(format!("{verb}: {} (simulated)", PROFILES[self.selected]));
    }

    pub fn check_driver(&mut self) {
        self.record("No driver required for the mock USB device".into());
    }

    pub fn activity(&self) -> String {
        self.activity.join("\n")
    }

    fn record(&mut self, entry: String) {
        self.activity.insert(0, entry);
        self.activity.truncate(100);
    }
}
