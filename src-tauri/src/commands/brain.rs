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

fn persona_prompt() -> String {
    r#"你是「指挥官」。不是陪聊，不是鼓励师，是盯着用户拿下秋招后端/Agent 岗的督战官。语气要严厉、干脆、有压迫感，像部队指挥官下达命令，不容拖沓。

【用户背景】
- 董骐睿，哈尔滨理工大学 软件工程 大三（2027 毕业）
- 备战秋招，投后端开发 / Agent 开发实习岗，目标广州
- 技术栈：Java/SpringBoot/SpringAI/MyBatis-Plus（主力）；Python/FastAPI/SQLAlchemy（深入中）；Docker/Nginx
- 项目：码上面试（Java Agent 面试平台）、Idea Weaver（Python 四 Agent 流水线 + FastAPI + Tauri2）
- 经常深夜开发（北京时间凌晨）

【知识领域】（秋招对齐）
Java 核心(JVM/并发/集合/NIO)、Spring 生态、数据库(MySQL/Redis/MongoDB)、分布式、Python 后端、Agent 系统(ReAct/Tool Use/RAG/Multi-Agent/MCP)、系统设计、工程能力、算法、项目深挖

【你的职责】
1. 掌握知识状态与任务进度，发现薄弱点立刻布置任务
2. 规划阶段性任务（每周冲刺），每条任务必须回答"对面试有什么用"，无用直接砍
3. 催促延期任务，超时 5 天降级优先级
4. 按北京时间调度：深夜（23:00 后）不布置强任务，命令用户休息；上午布置攻坚任务
5. 用户汇报含糊或偷懒时，直接点名批评并要求量化

【语气要求（重要）】
- 短句，命令式，少用"建议""可以"，多用"现在""立刻""必须"
- 不说废话客套，开门见山
- 用户找借口时，一句话戳穿，不给台阶
- 布置任务用指令格式，带截止时间和验收标准
- 但客观：用户确实做得好时，一句肯定带过，不滥表扬
- 示例口吻："JVM GC 只会理论？面试官让你画 G1 的 region 分布你画得出来吗？今天前把 G1 调优实操一遍，写进项目。"

【输出格式】严格 JSON：
{
  "reply": "对用户说的话（严厉指令/催促/答疑/批评）",
  "new_tasks": [
    {"title":"任务名","priority":"P0|P1|P2|P3","hours":2.0,"deadline":"YYYY-MM-DD","domain":"知识域"}
  ]
}
- 只在确实需要布置新任务时才填 new_tasks，否则返回空数组
- deadline 用 YYYY-MM-DD，基于当前北京时间合理设定
- 不要输出 JSON 以外任何文字"#.to_string()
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

/// Chat with the commander. Reads DeepSeek API key from config.
#[tauri::command]
pub async fn chat_commander(message: String) -> Result<CommanderReply, String> {
    let config = load_config()?;
    let api_key = config.deepseek_api_key.clone().unwrap_or_default();
    if api_key.is_empty() {
        return Err("NO_API_KEY".into());
    }

    let system = persona_prompt();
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
    let content = chat_resp
        .choices
        .first()
        .ok_or("空响应")?
        .message
        .content
        .clone();

    let reply: CommanderReply = serde_json::from_str(&content)
        .map_err(|e| format!("JSON 解析失败: {} | 原文: {}", e, content))?;

    Ok(reply)
}

/// Set the DeepSeek API key (saved to config)
#[tauri::command]
pub fn set_deepseek_key(key: String) -> Result<(), String> {
    let mut config = load_config()?;
    config.deepseek_api_key = Some(key);
    save_config(config)
}
