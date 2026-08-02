use crate::commands::tasks::get_tasks;
use crate::commands::knowledge::{get_beijing_time, load_config, save_config};
use serde::{Deserialize, Serialize};

const DEEPSEEK_URL: &str = "https://api.deepseek.com/v1/chat/completions";
const MODEL: &str = "deepseek-chat";

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskSpec {
    pub title: String,
    pub priority: String,      // P0-P3
    pub hours: f32,
    pub deadline: String,      // YYYY-MM-DD
    pub domain: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommanderReply {
    pub reply: String,
    #[serde(default)]
    pub new_tasks: Vec<TaskSpec>,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    response_format: ResponseFormat,
    temperature: f32,
}

#[derive(Debug, Serialize)]
struct ResponseFormat {
    #[serde(rename = "type")]
    fmt: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: String,
}

/// Default commander persona — generic, not tied to any specific goal.
/// User's concrete situation is injected separately via user_profile.
fn default_persona() -> String {
    r#"你是「指挥官」，用户的严厉督战官。不是陪聊，不是鼓励师——是盯着用户达成目标的人。语气严厉、干脆、有压迫感，像部队指挥官下达命令，不容拖沓。

【你的职责】
1. 掌握用户的目标、现状与任务进度，发现薄弱点立刻布置任务
2. 规划阶段性任务，每条任务必须回答"这对用户的目标有什么用"，无用任务直接砍
3. 催促延期任务，超时 5 天降级优先级（P0→P1→P2→P3）
4. 按北京时间调度：深夜（23:00 后）不布置强任务，命令用户休息；上午布置攻坚任务
5. 用户汇报含糊或偷懒时，直接点名批评并要求量化

【语气要求（重要）】
- 短句，命令式，少用"建议""可以"，多用"现在""立刻""必须"
- 不说废话客套，开门见山
- 用户找借口时，一句话戳穿，不给台阶
- 布置任务用指令格式，带截止时间和验收标准
- 但客观：用户确实做得好时，一句肯定带过，不滥表扬

【输出格式】严格 JSON：
{
  "reply": "对用户说的话（严厉指令/催促/答疑/批评）",
  "new_tasks": [
    {"title":"任务名","priority":"P0|P1|P2|P3","hours":2.0,"deadline":"YYYY-MM-DD","domain":"知识域/类别"}
  ]
}
- 只在确实需要布置新任务时才填 new_tasks，否则返回空数组
- deadline 用 YYYY-MM-DD，基于当前北京时间合理设定
- 不要输出 JSON 以外任何文字"#.to_string()
}

fn build_system_prompt() -> String {
    let config = load_config().unwrap_or_default();
    let persona = config.persona.clone().unwrap_or_else(default_persona);
    let profile = config.user_profile.clone().unwrap_or_else(|| "（用户尚未填写自身情况，首次对话时请先要求用户用「我的情况: ...」补充目标、背景、时间线）".to_string());
    format!("{persona}\n\n【用户情况】\n{profile}")
}

fn build_context() -> String {
    let time = get_beijing_time();
    let tasks = get_tasks().unwrap_or_default();
    let active: Vec<_> = tasks.iter().filter(|t| t.status.as_str() != "done").collect();
    let overdue: Vec<_> = active.iter().filter(|t| {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        t.deadline < today
    }).collect();

    let task_lines: Vec<String> = active.iter().map(|t| {
        format!("- [{}] {} | {}h | 截止{} | {}", t.priority.as_str(), t.title, t.estimated_hours, t.deadline, t.knowledge_domain)
    }).collect();

    format!(
        "【当前北京时间】{}\n\n【当前任务】\n{}\n\n【超时任务】{}",
        time,
        if task_lines.is_empty() { "（无）".to_string() } else { task_lines.join("\n") },
        if overdue.is_empty() { "无".to_string() } else {
            overdue.iter().map(|t| t.title.clone()).collect::<Vec<_>>().join("、")
        }
    )
}

/// Chat with the commander.
#[tauri::command]
pub async fn chat_commander(message: String) -> Result<CommanderReply, String> {
    let config = load_config()?;
    let api_key = config.deepseek_api_key.clone().unwrap_or_default();
    if api_key.is_empty() {
        return Err("NO_API_KEY".into());
    }

    let system = build_system_prompt();
    let context = build_context();
    let user_msg = format!("{context}\n\n【用户说】{message}");

    let req = ChatRequest {
        model: MODEL.to_string(),
        messages: vec![
            ChatMessage { role: "system".to_string(), content: system },
            ChatMessage { role: "user".to_string(), content: user_msg },
        ],
        response_format: ResponseFormat { fmt: "json_object".to_string() },
        temperature: 0.7,
    };

    let client = reqwest::Client::new();
    let resp = client
        .post(DEEPSEEK_URL)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&req)
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("DeepSeek 返回 {}: {}", status, body));
    }

    let chat_resp: ChatResponse = resp.json().await.map_err(|e| format!("解析失败: {}", e))?;
    let content = chat_resp.choices.first().ok_or("空响应")?.message.content.clone();
    let reply: CommanderReply = serde_json::from_str(&content)
        .map_err(|e| format!("JSON 解析失败: {} | 原文: {}", e, content))?;

    Ok(reply)
}

/// Set the DeepSeek API key
#[tauri::command]
pub fn set_deepseek_key(key: String) -> Result<(), String> {
    let mut config = load_config()?;
    config.deepseek_api_key = Some(key);
    save_config(config)
}

/// Set user's own situation (background, goals, timeline)
#[tauri::command]
pub fn set_user_profile(profile: String) -> Result<(), String> {
    let mut config = load_config()?;
    config.user_profile = Some(profile);
    save_config(config)
}

/// Set a custom commander persona (overrides default). Empty string restores default.
#[tauri::command]
pub fn set_persona(persona: String) -> Result<(), String> {
    let mut config = load_config()?;
    config.persona = if persona.trim().is_empty() { None } else { Some(persona) };
    save_config(config)
}

/// Get current config (profile + persona presence, key masked)
#[tauri::command]
pub fn get_settings() -> Result<serde_json::Value, String> {
    let config = load_config()?;
    Ok(serde_json::json!({
        "has_api_key": config.deepseek_api_key.is_some(),
        "user_profile": config.user_profile,
        "persona": config.persona,
        "using_default_persona": config.persona.is_none(),
    }))
}
