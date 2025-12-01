use std::{process::Command, time::Duration};

use chrono::{NaiveTime, Utc};
use chrono_tz::Asia::Kuala_Lumpur;
use cronjob::CronJob;

fn main() {
    let mut cron = CronJob::new("Test Cron", process_rule);
    let one_minute = Duration::from_secs(5);
    cron.set_checking_interval(one_minute.as_millis() as u64);
    cron.start_job();
}

fn process_rule(_: &str) {
    let rule_time = NaiveTime::from_hms_opt(22, 0, 0).unwrap();

    // Get current time in Kuala Lumpur
    let current_kl_time = Utc::now().with_timezone(&Kuala_Lumpur).time();

    // Check if current time is more than 9 PM
    if current_kl_time > rule_time {
        if is_cinnamon_active().is_ok() {
            match kill_cinnamon() {
                Ok(_) => println!("cinnamon killed"),
                Err(e) => println!("{}", e), // Only call once
            }
        }
    } else {
        println!("still playing in rule");
    }
}

fn is_cinnamon_active() -> Result<(), String> {
    // Get current user
    let whoami_output = Command::new("whoami")
        .output()
        .map_err(|e| format!("failed to get username: {}", e))?;
    let username = String::from_utf8_lossy(&whoami_output.stdout).trim().to_string();

    // Get session ID for current user
    let loginctl_list = Command::new("loginctl")
        .arg("--no-pager")
        .output()
        .map_err(|e| format!("failed to run loginctl: {}", e))?;
    
    let list_output = String::from_utf8_lossy(&loginctl_list.stdout);
    let session_id = list_output
        .lines()
        .find(|line| line.contains(&username))
        .and_then(|line| line.split_whitespace().next())
        .ok_or_else(|| format!("No session found for user {}", username))?;

    // Check if session is locked
    let lock_status = Command::new("loginctl")
        .arg("--no-pager")
        .arg("show-session")
        .arg(session_id)
        .arg("-p")
        .arg("LockedHint")
        .output()
        .map_err(|e| format!("failed to check lock status: {}", e))?;

    let output = String::from_utf8_lossy(&lock_status.stdout);
    if output.contains("LockedHint=no") {
        Ok(()) // Screen is NOT locked (cinnamon is active/unlocked)
    } else {
        Err("Screen is locked".to_string())
    }
}

fn kill_cinnamon() -> Result<(), String> {
    Command::new("cinnamon-screensaver-command")
        .arg("-l")
        .output()
        .map_err(|e| format!("failed to kill command: {}", e))?;

    Ok(())
}
