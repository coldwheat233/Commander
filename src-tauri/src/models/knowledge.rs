use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeNode {
    pub domain: String,
    pub topic: String,
    pub proficiency: u8, // 1-5
    pub last_reviewed: Option<String>,
    pub feishu_doc_link: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeMap {
    pub nodes: Vec<KnowledgeNode>,
    pub last_synced: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommanderConfig {
    pub feishu_space_id: Option<String>,
    pub beijing_offset_hours: i32,
    pub morning_check_hour: u32,
    pub evening_check_hour: u32,
    pub weekly_review_day: u32, // 0=Sun, 1=Mon, ...
    #[serde(default)]
    pub deepseek_api_key: Option<String>,
    #[serde(default)]
    pub user_profile: Option<String>,
    #[serde(default)]
    pub persona: Option<String>,
}

impl Default for CommanderConfig {
    fn default() -> Self {
        Self {
            feishu_space_id: None,
            beijing_offset_hours: 8,
            morning_check_hour: 9,
            evening_check_hour: 22,
            weekly_review_day: 0, // Sunday
            deepseek_api_key: None,
            user_profile: None,
            persona: None,
        }
    }
}
