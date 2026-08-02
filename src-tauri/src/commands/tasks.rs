use crate::models::task::{Priority, Task, TaskStatus};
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

fn tasks_path() -> PathBuf {
    data_dir().join("tasks.json")
}

#[tauri::command]
pub fn get_tasks() -> Result<Vec<Task>, String> {
    let path = tasks_path();
    if !path.exists() {
        return Ok(vec![]);
    }
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str::<Vec<Task>>(&content).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_task(
    title: String,
    priority: String,
    estimated_hours: f64,
    deadline: String,
    knowledge_domain: String,
) -> Result<Task, String> {
    let mut tasks = get_tasks().unwrap_or_default();

    let task = Task {
        id: uuid_v4(),
        title,
        priority: Priority::from_str(&priority),
        estimated_hours: estimated_hours as f32,
        deadline,
        knowledge_domain,
        status: TaskStatus::Todo,
        created_at: now_beijing(),
        completed_at: None,
    };

    tasks.push(task.clone());
    save_tasks(&tasks)?;
    Ok(task)
}

#[tauri::command]
pub fn complete_task(id: String) -> Result<Task, String> {
    let mut tasks = get_tasks()?;
    let task = tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or("Task not found")?;
    task.status = TaskStatus::Done;
    task.completed_at = Some(now_beijing());
    let result = task.clone();
    save_tasks(&tasks)?;
    Ok(result)
}

#[tauri::command]
pub fn update_task_status(id: String, status: String) -> Result<Task, String> {
    let mut tasks = get_tasks()?;
    let task = tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or("Task not found")?;
    task.status = match status.as_str() {
        "todo" => TaskStatus::Todo,
        "in_progress" => TaskStatus::InProgress,
        "done" => {
            task.completed_at = Some(now_beijing());
            TaskStatus::Done
        }
        _ => return Err("Invalid status".into()),
    };
    let result = task.clone();
    save_tasks(&tasks)?;
    Ok(result)
}

#[tauri::command]
pub fn delete_task(id: String) -> Result<(), String> {
    let mut tasks = get_tasks()?;
    tasks.retain(|t| t.id != id);
    save_tasks(&tasks)?;
    Ok(())
}

#[tauri::command]
pub fn get_overdue_tasks() -> Result<Vec<Task>, String> {
    let tasks = get_tasks()?;
    let now = Local::now().format("%Y-%m-%d").to_string();
    Ok(tasks
        .into_iter()
        .filter(|t| {
            matches!(t.status, TaskStatus::Todo | TaskStatus::InProgress)
                && t.deadline < now
        })
        .collect())
}

/// Auto-downgrade tasks overdue by >5 days: P0→P1→P2→P3
#[tauri::command]
pub fn downgrade_overdue_tasks() -> Result<Vec<Task>, String> {
    let mut tasks = get_tasks()?;
    let now = Local::now();
    let now_date = now.format("%Y-%m-%d").to_string();
    let mut changed = vec![];

    for t in tasks.iter_mut() {
        if matches!(t.status, TaskStatus::Todo | TaskStatus::InProgress) && t.deadline < now_date {
            // Parse deadline, check if >5 days overdue
            if let Ok(dl) = chrono::NaiveDate::parse_from_str(&t.deadline, "%Y-%m-%d") {
                if (now.date_naive() - dl).num_days() > 5 {
                    let new_p = match t.priority {
                        Priority::P0 => Priority::P1,
                        Priority::P1 => Priority::P2,
                        Priority::P2 => Priority::P3,
                        Priority::P3 => Priority::P3,
                    };
                    t.priority = new_p;
                    changed.push(t.clone());
                }
            }
        }
    }

    if !changed.is_empty() {
        save_tasks(&tasks)?;
    }
    Ok(changed)
}

fn save_tasks(tasks: &[Task]) -> Result<(), String> {
    let content = serde_json::to_string_pretty(tasks).map_err(|e| e.to_string())?;
    fs::write(tasks_path(), content).map_err(|e| e.to_string())
}

fn now_beijing() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn uuid_v4() -> String {
    // Simple UUID v4 implementation
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    format!("task_{:x}_{:x}", nanos, rand_u32())
}

fn rand_u32() -> u32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos()
}
