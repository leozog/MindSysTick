use crate::{
    periodic_scheduler::PeriodicScheduler, play_alarm::play_alarm, resources::tunes::Tune,
};
use std::io;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct AlarmScheduler {
    configuration: Arc<Mutex<AlarmConfiguration>>,
    pub sound_suspended_until: Arc<Mutex<Option<Instant>>>,
    scheduler: PeriodicScheduler,
}

struct AlarmConfiguration {
    volume: u8,
    tune: Tune,
}

impl AlarmScheduler {
    pub fn new(period: Duration, volume: u8, tune: Tune) -> io::Result<Self> {
        let configuration = Arc::new(Mutex::new(AlarmConfiguration { volume, tune }));
        let sound_suspended_until = Arc::new(Mutex::new(None));
        let scheduler_configuration = Arc::clone(&configuration);
        let scheduler_sound_suspended_until = Arc::clone(&sound_suspended_until);
        let scheduler = PeriodicScheduler::new(period, move || {
            play_scheduled_alarm(&scheduler_configuration, &scheduler_sound_suspended_until);
        })?;

        Ok(Self {
            configuration,
            sound_suspended_until,
            scheduler,
        })
    }

    pub fn set_volume(&self, volume: u8) -> io::Result<()> {
        let mut configuration = self.configuration.lock().map_err(|error| {
            io::Error::other(format!("alarm configuration lock poisoned: {error}"))
        })?;
        configuration.volume = volume;
        Ok(())
    }

    pub fn set_tune(&self, tune: Tune) -> io::Result<()> {
        let mut configuration = self.configuration.lock().map_err(|error| {
            io::Error::other(format!("alarm configuration lock poisoned: {error}"))
        })?;
        configuration.tune = tune;
        Ok(())
    }

    pub fn set_period(&self, period: Duration) -> io::Result<()> {
        self.scheduler.update_period(period)
    }

    pub fn play_test_alarm(&self) -> Result<(), Box<dyn std::error::Error>> {
        let (volume, tune) = {
            let configuration = self.configuration.lock().map_err(|error| {
                io::Error::other(format!("alarm configuration lock poisoned: {error}"))
            })?;
            (configuration.volume, configuration.tune)
        };
        play_alarm(tune, f32::from(volume) / 100.0)
    }
}

fn play_scheduled_alarm(
    configuration: &Mutex<AlarmConfiguration>,
    sound_suspended_until: &Mutex<Option<Instant>>,
) {
    match sound_suspended_until.lock() {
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

    let (volume, tune) = match configuration.lock() {
        Ok(configuration) => (configuration.volume, configuration.tune),
        Err(error) => {
            eprintln!("Scheduled alarm skipped due to configuration lock error: {error}");
            return;
        }
    };

    println!("Playing {} alarm...", tune.name);
    if let Err(error) = play_alarm(tune, f32::from(volume) / 100.0) {
        eprintln!("Failed to play scheduled alarm: {error}");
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
    use super::{sound_is_suspended, AlarmScheduler};
    use crate::resources::tunes::TUNES;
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

    #[test]
    fn constructor_creates_a_fully_configured_scheduler() {
        let scheduler = AlarmScheduler::new(Duration::from_secs(60), 55, TUNES[0]).unwrap();

        assert_eq!(
            {
                let configuration = scheduler.configuration.lock().unwrap();
                (configuration.volume, configuration.tune)
            },
            (55, TUNES[0])
        );
        scheduler.set_period(Duration::from_secs(30)).unwrap();
    }
}
