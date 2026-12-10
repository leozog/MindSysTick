use chrono::{Local, Timelike};
use std::io;
use std::sync::{
    Arc, Mutex,
    mpsc::{self, RecvTimeoutError, Sender},
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct PeriodicScheduler {
    period: Arc<Mutex<Duration>>,
    period_updates: Sender<()>,
    _thread: JoinHandle<()>,
}

impl PeriodicScheduler {
    pub fn new(initial_period: Duration, on_alarm: impl Fn() + Send + 'static) -> io::Result<Self> {
        if initial_period.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "scheduler period must be greater than zero",
            ));
        }

        let period = Arc::new(Mutex::new(initial_period));
        let scheduler_period = Arc::clone(&period);
        let (period_updates, updates) = mpsc::channel();

        let thread = thread::Builder::new()
            .name("event-scheduler".to_owned())
            .spawn(move || {
                loop {
                    let period = match scheduler_period.lock() {
                        Ok(period) => *period,
                        Err(error) => {
                            eprintln!("Failed to read scheduler period: {error}");
                            return;
                        }
                    };
                    let now = Local::now();
                    let elapsed_since_midnight =
                        Duration::from_secs(u64::from(now.num_seconds_from_midnight()))
                            + Duration::from_nanos(u64::from(now.nanosecond()));

                    match updates
                        .recv_timeout(delay_until_next_event(elapsed_since_midnight, period))
                    {
                        Ok(()) => {}
                        Err(RecvTimeoutError::Timeout) => on_alarm(),
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            })?;

        Ok(Self {
            period,
            period_updates,
            _thread: thread,
        })
    }

    pub fn update_period(&self, period: Duration) -> io::Result<()> {
        if period.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "scheduler period must be greater than zero",
            ));
        }

        let mut current_period = self.period.lock().map_err(|error| {
            io::Error::new(
                io::ErrorKind::Other,
                format!("scheduler period lock poisoned: {error}"),
            )
        })?;
        *current_period = period;
        self.period_updates
            .send(())
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "scheduler thread has stopped"))
    }
}

fn delay_until_next_event(elapsed_since_midnight: Duration, period: Duration) -> Duration {
    let elapsed = elapsed_since_midnight.as_nanos();
    let period = period.as_nanos();
    let remainder = elapsed % period;
    if remainder == 0 {
        Duration::ZERO
    } else {
        Duration::from_nanos((period - remainder) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::{PeriodicScheduler, delay_until_next_event};
    use std::time::Duration;

    #[test]
    fn schedules_at_periods_from_midnight() {
        let period = Duration::from_secs(15 * 60);
        assert_eq!(
            delay_until_next_event(Duration::from_secs(14 * 60 + 30), period),
            Duration::from_secs(30)
        );
        assert_eq!(
            delay_until_next_event(Duration::from_secs(15 * 60), period),
            Duration::ZERO
        );
    }

    #[test]
    fn preserves_subsecond_alignment() {
        assert_eq!(
            delay_until_next_event(
                Duration::from_millis(15 * 60 * 1000 - 500),
                Duration::from_secs(15 * 60)
            ),
            Duration::from_millis(500)
        );
    }

    #[test]
    fn updates_period_and_rejects_zero() {
        let scheduler = PeriodicScheduler::new(Duration::from_secs(60), || {}).unwrap();

        scheduler.update_period(Duration::from_secs(30)).unwrap();
        assert_eq!(*scheduler.period.lock().unwrap(), Duration::from_secs(30));
        assert_eq!(
            scheduler.update_period(Duration::ZERO).unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
    }
}
