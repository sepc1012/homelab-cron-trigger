use chrono::{Duration as ChronoDuration, Local, NaiveTime};
use reqwest::blocking::Client;
use std::env;
use std::thread;
use std::time::Duration;

fn main() {
    println!("[INFO] Starting Rust Nightly Cron Container...");

    let system_key = match env::var("SYSTEM_CRON_KEY") {
        Ok(key) => key,
        Err(_) => {
            eprintln!("[CRITICAL] Error: SYSTEM_CRON_KEY environment variable is not set.");
            std::process::exit(1);
        }
    };

    let url_asu = match env::var("BACKEND_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("[CRITICAL] Error: BACKEND_URL environment variable is not set.");
            std::process::exit(1);
        }
    };

    println!("[INFO] Target URL configured as: {}", url_asu);

    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap();

    loop {
        let now = Local::now();
        let target_time = NaiveTime::from_hms_opt(2, 0, 0).unwrap(); // 02:00:00 AM

        let mut next_run = now.date_naive().and_time(target_time);

        if now.time() >= target_time {
            next_run += ChronoDuration::days(1);
        }

        let wait_duration = (next_run - now.naive_local())
            .to_std()
            .unwrap_or(Duration::from_secs(1));

        println!(
            "[INFO] Next trigger scheduled for: {} (sleeping for {} seconds)...",
            next_run.format("%Y-%m-%d %H:%M:%S"),
            wait_duration.as_secs()
        );

        thread::sleep(wait_duration);

        println!("[INFO] [RUST CRON] Executing scheduled 02:00 AM trigger...");

        match client
            .post(&url_asu)
            .header("X-System-Key", &system_key)
            .send()
        {
            Ok(res) if res.status().is_success() => {
                println!("[SUCCESS] [RUST CRON] Signal delivered successfully to Spring Boot.");
            }
            Ok(res) => eprintln!(
                "[ERROR] [RUST CRON] Target responded with HTTP error code: {}",
                res.status()
            ),
            Err(e) => eprintln!("[CRITICAL] [RUST CRON] Could not connect to target: {}", e),
        }

        thread::sleep(Duration::from_secs(5));
    }
}