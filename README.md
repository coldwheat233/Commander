# Commander — 秋招备战指挥官

一个常驻桌面的 AI 督战官，盯着你拿下秋招后端 / Agent 开发岗。

指挥官以二次元形象吸附在桌面，hover 展开任务面板，支持自然语言对话、任务规划、飞书知识库同步、定时催促与任务降级。后端接 DeepSeek，人格严厉，对标面试官。

## 功能

- **桌面常驻** — 二次元角色 + 帧动画（待机 / 说话），可拖动，hover 展开毛玻璃面板
- **对话指挥** — 接 DeepSeek，指挥官按严厉督战官人格回复，可主动布置任务
- **任务系统** — P0-P3 优先级、截止时间、知识域，本地 JSON 持久化
- **飞书知识库** — 通过 `lark-cli` 读取飞书 Wiki 空间，掌握你的知识状态
- **定时催促** — 随机 30-60 分钟催促一次，超时任务自动降级（>5 天 P0→P1→…）
- **北京时间调度** — 早报 / 晚报 / 周回顾，深夜不布置强任务
- **系统通知 + 语音** — 指挥官说话时弹通知、播语音、切 speak 动画
- **单实例** — 系统托盘仅一个，重复启动聚焦已有窗口

## 技术栈

- **前端**: React 19 + TypeScript + Vite + Zustand
- **桌面**: Tauri 2（Rust 后端，透明无边框窗口、系统托盘、单实例）
- **LLM**: DeepSeek API（OpenAI 兼容协议）
- **飞书**: `@larksuite/cli`（官方 CLI，扫码授权）
- **定时**: Rust tokio 后台调度器

## 快速开始

### 1. 环境依赖

- Node.js ≥ 20
- Rust（stable）
- 飞书账号

### 2. 安装飞书 CLI 并授权

```bash
npm install -g @larksuite/cli
lark-cli config init --new --brand feishu --lang zh
lark-cli auth login --recommend
lark-cli doctor   # 验证
```

### 3. 运行 Commander

```bash
cd commander
npm install
npm run tauri dev
```

### 4. 配置 DeepSeek 密钥

应用启动后，在输入框输入：

```
setkey: sk-你的DeepSeek密钥
```

密钥本地存储于配置文件，不上传。

## 使用

| 输入 | 效果 |
|------|------|
| 任意自然语言 | 指挥官对话回复，可布置任务 |
| `完成: 任务名` | 快速标记任务完成 |
| `setkey: sk-xxx` | 配置 DeepSeek 密钥 |

指挥官会根据当前任务进度、超时情况、北京时间主动催促与规划。

## 项目结构

```
commander/
├── src/                      # React 前端
│   ├── components/           # Character / Panel / TaskList / Clock ...
│   ├── hooks/                # useDrawer / useTasks
│   └── store/                # Zustand 全局状态
├── src-tauri/src/            # Rust 后端
│   ├── commands/             # tasks / feishu / brain / scheduler
│   └── models/               # 数据模型
└── public/                   # 角色 PNG 帧序列 + 语音
```

## 配置文件

- Windows: `%APPDATA%/com.dongqirui.commander/`
  - `tasks.json` — 任务队列
  - `knowledge.json` — 知识地图缓存
  - `config.json` — 飞书空间 ID、DeepSeek 密钥、提醒时间

## License

MIT
