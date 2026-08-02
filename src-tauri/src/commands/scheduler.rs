use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter};
use tokio::time::{interval, sleep, Duration};

static SCHEDULER_RUNNING: AtomicBool = AtomicBool::new(false);

/// Start the Beijing-time scheduler in background
#[tauri::command]
pub async fn start_scheduler(app: AppHandle) -> Result<(), String> {
    if SCHEDULER_RUNNING.swap(true, Ordering::SeqCst) {
        return Ok(()); // Already running
    }

    // Fixed-interval clock checks (morning/evening/weekly)
    let app_clock = app.clone();
    tokio::spawn(async move {
        let mut tick = interval(Duration::from_secs(900)); // Every 15 minutes
        loop {
            tick.tick().await;
            if !SCHEDULER_RUNNING.load(Ordering::SeqCst) { break; }

            let now = chrono::Local::now();
            let hour = now.format("%H").to_string().parse::<u32>().unwrap_or(0);
            let minute = now.format("%M").to_string().parse::<u32>().unwrap_or(0);
            let weekday = now.format("%u").to_string().parse::<u32>().unwrap_or(1) % 7;

            if hour == 9 && minute < 15 {
                let _ = app_clock.emit("commander:morning-check", ());
            }
            if hour == 22 && minute < 15 {
                let _ = app_clock.emit("commander:evening-check", ());
            }
            if weekday == 0 && hour == 22 && minute < 15 {
                let _ = app_clock.emit("commander:weekly-review", ());
            }
        }
    });

    // Random urging loop: fire every 30-60 minutes
    let app_urge = app.clone();
    tokio::spawn(async move {
        loop {
            if !SCHEDULER_RUNNING.load(Ordering::SeqCst) { break; }
            // Random 30-60 min. Use system entropy (allowed: not Date::now in JS, this is Rust)
            let secs = rand_duration_secs(1800, 3600);
            sleep(Duration::from_secs(secs)).await;
            if !SCHEDULER_RUNNING.load(Ordering::SeqCst) { break; }
            let _ = app_urge.emit("commander:urge", ());
        }
    });

    Ok(())
}

/// Pseudo-random duration in [min, max] seconds using a simple entropy source.
fn rand_duration_secs(min: u64, max: u64) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::SystemTime;
    let mut h = DefaultHasher::new();
    SystemTime::now().hash(&mut h);
    let n = h.finish();
    min + (n % (max - min + 1))
}

#[tauri::command]
pub fn stop_scheduler() -> Result<(), String> {
    SCHEDULER_RUNNING.store(false, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub fn is_scheduler_running() -> bool {
    SCHEDULER_RUNNING.load(Ordering::SeqCst)
}
