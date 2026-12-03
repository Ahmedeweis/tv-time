#[allow(unused_imports)]
use crate::prelude::*;

// --- Automatic daily backup --- //
// Settings live in database/backup-settings.json, backups in database/backups/.
// If the app was closed at the scheduled time, the backup runs on the next launch.

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BackupSettings {
    pub enabled: bool,
    pub hour: u32,   // 0-23, local time
    pub minute: u32, // 0-59
    pub keep: usize, // how many daily backups to keep
}

fn default_backup_settings() -> BackupSettings {
    BackupSettings { enabled: true, hour: 3, minute: 0, keep: 7 }
}

fn backup_settings_path() -> std::path::PathBuf {
    get_app_data_dir().join("backup-settings.json")
}

fn load_backup_settings() -> BackupSettings {
    let path = backup_settings_path();
    match std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str::<BackupSettings>(&s).ok()) {
        Some(s) => s,
        None => {
            let d = default_backup_settings();
            if let Ok(json) = serde_json::to_string_pretty(&d) {
                let _ = std::fs::write(&path, json);
            }
            d
        }
    }
}

#[tauri::command]
pub fn get_backup_settings() -> BackupSettings {
    load_backup_settings()
}

#[tauri::command]
pub fn save_backup_settings(settings: BackupSettings) -> Result<BackupSettings, String> {
    if settings.hour > 23 || settings.minute > 59 || settings.keep == 0 {
        return Err("Invalid backup settings".to_string());
    }
    let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(backup_settings_path(), json).map_err(|e| e.to_string())?;
    Ok(settings)
}

async fn run_backup(db: &Arc<Mutex<Connection>>, date: &str, keep: usize) -> Result<(), String> {
    let dir = get_app_data_dir().join("backups");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let final_path = dir.join(format!("tv-time-clone_{}.db", date));
    let tmp_path = dir.join(format!("tv-time-clone_{}.db.tmp", date));
    let _ = std::fs::remove_file(&tmp_path);
    {
        let conn = db.lock().await;
        conn.execute(
            &format!("VACUUM INTO '{}'", tmp_path.to_string_lossy().replace('\'', "''")),
            [],
        )
        .map_err(|e| format!("Auto backup failed: {}", e))?;
    }
    std::fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;

    // Keep only the newest `keep` backups (names sort by date)
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("tv-time-clone_") && n.ends_with(".db"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    while files.len() > keep {
        let old = files.remove(0);
        let _ = std::fs::remove_file(old);
    }
    println!("Auto backup saved: {}", final_path.display());
    Ok(())
}

pub async fn start_auto_backup_task(db: Arc<Mutex<Connection>>) {
    loop {
        let settings = load_backup_settings();
        if settings.enabled {
            let now = chrono::Local::now();
            let date = now.format("%Y-%m-%d").to_string();
            let due = {
                use chrono::Timelike;
                (now.hour(), now.minute()) >= (settings.hour, settings.minute)
            };
            let exists = get_app_data_dir()
                .join("backups")
                .join(format!("tv-time-clone_{}.db", date))
                .exists();
            if due && !exists {
                if let Err(e) = run_backup(&db, &date, settings.keep).await {
                    eprintln!("{}", e);
                }
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
    }
}
