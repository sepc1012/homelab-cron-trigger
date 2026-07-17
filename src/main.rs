use reqwest::blocking::Client;
use std::time::Duration;
use std::env;

fn main() {
    println!("[INFO] Initiating nightly server maintenance trigger...");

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
    
    match client.post(&url_asu).header("X-System-Key", &system_key).send() {
        Ok(res) if res.status().is_success() => {
            println!("[SUCCESS] Backend target processed successfully.");
        }
        Ok(res) => eprintln!("[ERROR] Target responded with an error code: {}", res.status()),
        Err(e) => eprintln!("[CRITICAL] Could not connect to target: {}", e),
    }

    println!("[INFO] Tasks completed. Closing Rust container.");
}