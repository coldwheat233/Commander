use crate::models::knowledge::{KnowledgeMap, KnowledgeNode};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn data_dir() -> PathBuf {
    let base = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("AppData/Roaming/com.dongqirui.commander");
    fs::create_dir_all(&base).ok();
    base
}

fn knowledge_path() -> PathBuf {
    data_dir().join("knowledge.json")
}

// --- lark-cli response wrappers ---

#[derive(Debug, Deserialize)]
struct LarkResponse<T> {
    ok: bool,
    data: Option<T>,
    #[allow(dead_code)]
    meta: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct SpaceListData {
    spaces: Vec<SpaceItem>,
}

#[derive(Debug, Deserialize)]
struct SpaceItem {
    space_id: String,
    name: String,
    description: String,
}

#[derive(Debug, Deserialize)]
struct NodeListData {
    nodes: Vec<NodeItem>,
}

#[derive(Debug, Deserialize)]
struct NodeItem {
    node_token: String,
    title: String,
    node_type: String,
    obj_type: String,
    obj_token: String,
    has_child: bool,
    parent_node_token: String,
    space_id: String,
}

// --- Public response types ---

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WikiSpace {
    pub space_id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WikiNode {
    pub node_token: String,
    pub title: String,
    pub node_type: String,
    pub obj_type: String,
    pub has_child: bool,
    pub space_id: String,
}

// --- Commands ---

/// List all wiki spaces via lark-cli
#[tauri::command]
pub async fn list_wiki_spaces() -> Result<Vec<WikiSpace>, String> {
    let output = Command::new("lark-cli")
        .args(["wiki", "+space-list"])
        .output()
        .map_err(|e| format!("lark-cli 未就绪: {}. 请先运行: npm install -g @larksuite/cli", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        // Try to extract error from stdout (lark-cli outputs JSON even on error)
        if let Ok(err) = serde_json::from_str::<LarkResponse<serde_json::Value>>(&stdout) {
            return Err(format!("飞书错误: {:?}", err.ok));
        }
        return Err(format!("lark-cli 错误: {}", stderr));
    }

    let resp: LarkResponse<SpaceListData> =
        serde_json::from_str(&stdout).map_err(|e| format!("解析失败: {}\nRaw: {}", e, stdout))?;

    let spaces = resp
        .data
        .map(|d| {
            d.spaces
                .into_iter()
                .map(|s| WikiSpace {
                    space_id: s.space_id,
                    name: s.name,
                    description: s.description,
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(spaces)
}

/// List nodes in a wiki space
#[tauri::command]
pub async fn list_wiki_nodes(space_id: String) -> Result<Vec<WikiNode>, String> {
    let output = Command::new("lark-cli")
        .args(["wiki", "+node-list", "--space-id", &space_id])
        .output()
        .map_err(|e| format!("lark-cli 未就绪: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);

    if !output.status.success() {
        return Err(format!("lark-cli 错误: {}", stdout));
    }

    let resp: LarkResponse<NodeListData> =
        serde_json::from_str(&stdout).map_err(|e| format!("解析失败: {}\nRaw: {}", e, stdout))?;

    let nodes = resp
        .data
        .map(|d| {
            d.nodes
                .into_iter()
                .map(|n| WikiNode {
                    node_token: n.node_token,
                    title: n.title,
                    node_type: n.node_type,
                    obj_type: n.obj_type,
                    has_child: n.has_child,
                    space_id: n.space_id,
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(nodes)
}

/// Fetch document content by node_token
#[tauri::command]
pub async fn get_doc_content(node_token: String) -> Result<String, String> {
    let output = Command::new("lark-cli")
        .args(["docs", "+fetch", "--doc", &node_token])
        .output()
        .map_err(|e| format!("lark-cli 未就绪: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);

    if !output.status.success() {
        return Err(format!("获取文档失败: {}", stdout));
    }

    Ok(stdout.to_string())
}

/// Save knowledge map locally
#[tauri::command]
pub fn save_knowledge_map(map: KnowledgeMap) -> Result<(), String> {
    let content = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    fs::write(knowledge_path(), content).map_err(|e| e.to_string())
}

/// Load knowledge map from local cache
#[tauri::command]
pub fn load_knowledge_map() -> Result<KnowledgeMap, String> {
    let path = knowledge_path();
    if !path.exists() {
        return Ok(KnowledgeMap {
            nodes: vec![],
            last_synced: None,
        });
    }
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str::<KnowledgeMap>(&content).map_err(|e| e.to_string())
}

/// Merge knowledge nodes from feishu scan into local cache
#[tauri::command]
pub fn merge_knowledge_nodes(nodes: Vec<KnowledgeNode>) -> Result<KnowledgeMap, String> {
    let mut map = load_knowledge_map().unwrap_or(KnowledgeMap {
        nodes: vec![],
        last_synced: None,
    });

    for node in nodes {
        // Update existing or add new
        if let Some(existing) = map
            .nodes
            .iter_mut()
            .find(|n| n.domain == node.domain && n.topic == node.topic)
        {
            existing.feishu_doc_link = node.feishu_doc_link;
        } else {
            map.nodes.push(node);
        }
    }

    map.last_synced = Some(chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    save_knowledge_map(map.clone())?;
    Ok(map)
}
