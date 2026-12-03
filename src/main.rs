mod beep;
mod menu;
mod scheduler;

use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
    mpsc,
};
use std::time::Duration;

struct AlarmScheduler {
    volume: Arc<AtomicU8>,
    _scheduler: scheduler::Scheduler,
}

impl AlarmScheduler {
    fn new(
        initial_period: Duration,
        period_updates: mpsc::Receiver<Duration>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let volume = Arc::new(AtomicU8::new(30));
        let scheduler_volume = Arc::clone(&volume);
        let scheduler = scheduler::Scheduler::new(initial_period, period_updates, move || {
            println!("Playing submarine dive alarm...");
            let volume = f32::from(scheduler_volume.load(Ordering::Relaxed)) / 100.0;
            if let Err(error) = play_alarm(volume) {
                eprintln!("Failed to play scheduled alarm: {error}");
            }
        })?;

        Ok(Self {
            volume,
            _scheduler: scheduler,
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let initial_period = Duration::from_secs(15 * 60);
    let (period_sender, period_updates) = mpsc::channel();
    let alarm_scheduler = AlarmScheduler::new(initial_period, period_updates)?;
    let volume = Arc::clone(&alarm_scheduler.volume);

    let period_menu = menu::SingleSelectList::new(
        "Alarm period",
        [
            ("1 min", Duration::from_secs(60)),
            ("2 min", Duration::from_secs(2 * 60)),
            ("5 min", Duration::from_secs(5 * 60)),
            ("10 min", Duration::from_secs(10 * 60)),
            ("15 min", Duration::from_secs(15 * 60)),
            ("30 min", Duration::from_secs(30 * 60)),
            ("1 h", Duration::from_secs(60 * 60)),
            ("2 h", Duration::from_secs(2 * 60 * 60)),
            ("4 h", Duration::from_secs(4 * 60 * 60)),
        ],
        move |period| {
            if let Err(error) = period_sender.send(period) {
                eprintln!("Failed to update alarm period: {error}");
            }
            println!("Selected alarm period: {period:?}");
        },
    )
    .selected(initial_period);

    let selected_volume = Arc::clone(&volume);
    let volume_menu = menu::SingleSelectList::new(
        "Volume",
        [("Low", 30_u8), ("Medium", 60), ("High", 100)],
        move |value| {
            selected_volume.store(value, Ordering::Relaxed);
            println!("Selected volume: {value}%");
        },
    )
    .selected(30);

    let current_volume = Arc::clone(&volume);
    let test_alarm = menu::Button::new("Test Alarm", move || {
        println!("Testing alarm sound...");
        let volume = f32::from(current_volume.load(Ordering::Relaxed)) / 100.0;
        if let Err(error) = play_alarm(volume) {
            eprintln!("Failed to play alarm: {error}");
        }
    });

    menu::TrayMenu::new(
        "MindSysTick",
        vec![period_menu.into(), volume_menu.into(), test_alarm.into()],
    )?
    .run()?;
    Ok(())
}

fn play_alarm(volume: f32) -> Result<(), Box<dyn std::error::Error>> {
    beep::beep(
        [
            beep::tone(660.0, 180),
            beep::tone(440.0, 180),
            beep::tone(660.0, 180),
            beep::tone(440.0, 420),
            beep::pause(250),
            beep::tone(660.0, 180),
            beep::tone(440.0, 180),
            beep::tone(660.0, 180),
            beep::tone(440.0, 420),
            beep::pause(300),
            beep::tone_with_volume(880.0, 0.75, 100),
            beep::tone_with_volume(660.0, 0.75, 100),
            beep::tone(440.0, 600),
        ],
        volume,
    )?;
    Ok(())
}
