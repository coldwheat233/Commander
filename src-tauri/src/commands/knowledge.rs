use crate::models::knowledge::CommanderConfig;
use chrono::Local;
use std::fs;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    let base = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("AppData/Roaming/com.dongqirui.commander");
    fs::create_dir_all(&base).ok();
    base
}

fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

/// Get default knowledge domains for autumn recruitment
#[tauri::command]
pub fn get_default_domains() -> Vec<String> {
    vec![
        "Java 核心".into(),
        "Spring 生态".into(),
        "数据库".into(),
        "分布式系统".into(),
        "Python 后端".into(),
        "Agent 系统".into(),
        "系统设计".into(),
        "工程能力".into(),
        "算法".into(),
        "项目深挖".into(),
    ]
}

/// Get Beijing time now
#[tauri::command]
pub fn get_beijing_time() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Get today's date in Beijing time
#[tauri::command]
pub fn get_today_date() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

/// Get day of week (0=Sun, 1=Mon, ..., 6=Sat) in Beijing time
#[tauri::command]
pub fn get_beijing_weekday() -> u32 {
    Local::now().format("%u").to_string().parse::<u32>().unwrap_or(1) % 7
}

/// Load Commander config
#[tauri::command]
pub fn load_config() -> Result<CommanderConfig, String> {
    let path = config_path();
    if !path.exists() {
        let config = CommanderConfig::default();
        save_config_inner(&config)?;
        return Ok(config);
    }
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str::<CommanderConfig>(&content).map_err(|e| e.to_string())
}

/// Save Commander config
#[tauri::command]
pub fn save_config(config: CommanderConfig) -> Result<(), String> {
    save_config_inner(&config)
}

fn save_config_inner(config: &CommanderConfig) -> Result<(), String> {
    let content = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(config_path(), content).map_err(|e| e.to_string())
}
