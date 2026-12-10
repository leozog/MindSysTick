use crate::{
    periodic_scheduler::PeriodicScheduler,
    play_alarm::play_alarm,
    resources::tunes::{DEFAULT_TUNE, Tune},
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU8, Ordering},
};
use std::time::{Duration, Instant};

pub struct AlarmScheduler {
    pub volume: Arc<AtomicU8>,
    pub tune: Arc<Mutex<Tune>>,
    pub sound_suspended_until: Arc<Mutex<Option<Instant>>>,
    scheduler: PeriodicScheduler,
}

impl AlarmScheduler {
    pub fn new(initial_period: Duration) -> Result<Self, Box<dyn std::error::Error>> {
        let volume = Arc::new(AtomicU8::new(30));
        let scheduler_volume = Arc::clone(&volume);
        let tune = Arc::new(Mutex::new(DEFAULT_TUNE));
        let scheduler_tune = Arc::clone(&tune);
        let sound_suspended_until = Arc::new(Mutex::new(None));
        let scheduler_sound_suspended_until = Arc::clone(&sound_suspended_until);
        let scheduler = PeriodicScheduler::new(initial_period, move || {
            match scheduler_sound_suspended_until.lock() {
                Ok(mut suspended_until) => {
                    if sound_is_suspended(&mut suspended_until, Instant::now()) {
                        println!("Scheduled alarm skipped while sound is suspended");
                        return;
                    }
                }
                Err(error) => {
                    eprintln!("Failed to check sound suspension: {error}");
                }
            }

            let tune = match scheduler_tune.lock() {
                Ok(tune) => *tune,
                Err(error) => {
                    eprintln!("Failed to get selected alarm tune: {error}");
                    return;
                }
            };
            println!("Playing {} alarm...", tune.name);
            let volume = f32::from(scheduler_volume.load(Ordering::Relaxed)) / 100.0;
            if let Err(error) = play_alarm(tune, volume) {
                eprintln!("Failed to play scheduled alarm: {error}");
            }
        })?;

        Ok(Self {
            volume,
            tune,
            sound_suspended_until,
            scheduler,
        })
    }

    pub fn update_period(&self, period: Duration) -> std::io::Result<()> {
        self.scheduler.update_period(period)
    }
}

fn sound_is_suspended(suspended_until: &mut Option<Instant>, now: Instant) -> bool {
    match *suspended_until {
        Some(expiration) if now < expiration => true,
        _ => {
            *suspended_until = None;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sound_is_suspended;
    use std::time::{Duration, Instant};

    #[test]
    fn suspension_expires_at_its_deadline() {
        let now = Instant::now();
        let mut suspended_until = Some(now + Duration::from_secs(60));

        assert!(sound_is_suspended(&mut suspended_until, now));
        assert!(!sound_is_suspended(
            &mut suspended_until,
            now + Duration::from_secs(60)
        ));
        assert_eq!(suspended_until, None);
    }
}
