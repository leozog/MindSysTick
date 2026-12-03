use chrono::{Local, Timelike};
use std::io;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct Scheduler {
    _thread: JoinHandle<()>,
}

impl Scheduler {
    pub fn new(
        mut period: Duration,
        period_updates: Receiver<Duration>,
        on_alarm: impl Fn() + Send + 'static,
    ) -> io::Result<Self> {
        if period.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "scheduler period must be greater than zero",
            ));
        }

        let thread = thread::Builder::new()
            .name("alarm-scheduler".to_owned())
            .spawn(move || {
                loop {
                    let now = Local::now();
                    let elapsed_since_midnight =
                        Duration::from_secs(u64::from(now.num_seconds_from_midnight()))
                            + Duration::from_nanos(u64::from(now.nanosecond()));

                    match period_updates
                        .recv_timeout(delay_until_next_alarm(elapsed_since_midnight, period))
                    {
                        Ok(new_period) if new_period.is_zero() => {
                            eprintln!("Ignoring scheduler period of zero");
                        }
                        Ok(new_period) => period = new_period,
                        Err(RecvTimeoutError::Timeout) => on_alarm(),
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            })?;

        Ok(Self { _thread: thread })
    }
}

fn delay_until_next_alarm(elapsed_since_midnight: Duration, period: Duration) -> Duration {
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
    use super::delay_until_next_alarm;
    use std::time::Duration;

    #[test]
    fn schedules_at_periods_from_midnight() {
        let period = Duration::from_secs(15 * 60);
        assert_eq!(
            delay_until_next_alarm(Duration::from_secs(14 * 60 + 30), period),
            Duration::from_secs(30)
        );
        assert_eq!(
            delay_until_next_alarm(Duration::from_secs(15 * 60), period),
            Duration::ZERO
        );
    }

    #[test]
    fn preserves_subsecond_alignment() {
        assert_eq!(
            delay_until_next_alarm(
                Duration::from_millis(15 * 60 * 1000 - 500),
                Duration::from_secs(15 * 60)
            ),
            Duration::from_millis(500)
        );
    }
}
