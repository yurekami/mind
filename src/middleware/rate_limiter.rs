use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

pub enum Action {
    Search,
    Store,
    Vote,
    Install,
}

struct Window {
    count: u32,
    started_at: Instant,
}

pub struct RateLimiter {
    windows: Mutex<HashMap<String, Window>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            windows: Mutex::new(HashMap::new()),
        }
    }

    pub fn check(&self, key: &str, action: &Action) -> Result<(), u64> {
        let limit = Self::limit_for(action);
        let window_duration_secs = 60;

        let mut windows = self.windows.lock().unwrap();

        let now = Instant::now();
        let entry = windows.entry(key.to_string()).or_insert(Window {
            count: 0,
            started_at: now,
        });

        // Check if window expired
        let elapsed = now.duration_since(entry.started_at).as_secs();
        if elapsed >= window_duration_secs {
            // Reset window
            entry.count = 0;
            entry.started_at = now;
        }

        // Check limit
        if entry.count >= limit {
            let seconds_until_reset = window_duration_secs - elapsed;
            return Err(seconds_until_reset);
        }

        // Increment counter
        entry.count += 1;
        Ok(())
    }

    fn limit_for(action: &Action) -> u32 {
        match action {
            Action::Search => 60,
            Action::Store => 10,
            Action::Vote => 30,
            Action::Install => 10,
        }
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}
