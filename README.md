# Tomorin Companion

一个 Tauri v2 + React + TypeScript 桌宠项目，当前版本为 V0.4-beta。

项目气质来自“安静、诗意、内向、陪伴感”。所有视觉、短句和交互文案都是原创占位，不复刻任何官方角色。当前桌宠形象仍沿用 V0.1 的 CSS/SVG 占位角色，后续可替换为 PNG 序列帧、spritesheet、Live2D 或 Spine 渲染器。

## 版权说明

这是非官方 fan-made 项目。

- 不使用官方图片
- 不使用官方歌词
- 不使用官方台词
- 不使用官方语音
- 不使用官方 Live2D 模型
- 不使用受版权保护素材

当前桌宠形象、托盘图标、短句和提示词均为原创占位内容。

## 技术栈

| 模块 | 技术 |
| --- | --- |
| 桌面运行时 | Tauri v2 |
| 前端 | React + TypeScript |
| 构建 | Vite |
| 样式 | 普通 CSS |
| 状态管理 | React reducer |
| 托盘 / 状态栏 | Tauri tray |
| 窗口状态 | tauri-plugin-window-state |
| AI 请求 | Rust command + reqwest |

## 本地运行

需要先安装 Node.js、npm 和 Rust 工具链。

```bash
npm install
npm run tauri dev
```

只查看前端页面：

```bash
npm run dev
```

构建前端：

```bash
npm run build
```

检查 Rust 端：

```bash
cd src-tauri
cargo check
```

## 当前功能

### V0.1 基础桌宠

- 透明主窗口，尺寸 320x380
- 无边框、不可缩放、始终置顶
- 原创 SVG/CSS 桌宠占位形象
- 点击桌宠显示随机原创短句
- 气泡 3 秒后自动消失
- idle 浮动、呼吸、眨眼动画
- 按住并移动超过 5px 后拖动整个窗口
- 使用 `tauri-plugin-window-state` 恢复主窗口位置

### V0.2 状态机增强

- 支持 `idle`、`talking`、`dragging`、`sleeping`、`thinking`、`hidden`、`paused`、`error`
- 使用 `petReducer` 集中处理状态切换
- 增加状态和动画映射
- 本地短句按 `idle`、`talking`、`sleeping`、`thinking`、`error` 分类
- 增加轻量心情输入框
- 发送心情后进入 `thinking`，成功进入 `talking`，失败进入 `error`
- `mock` provider 无需网络和 API key

### V0.3 托盘 / 状态栏

- 应用启动后创建系统托盘 / macOS 菜单栏图标
- 托盘 tooltip 同步显示当前状态，例如 `Tomorin Companion — idle`
- 左键点击托盘图标显示或隐藏桌宠窗口
- 托盘菜单包含：
  - Show / Hide Pet
  - Wake / Sleep
  - Pause / Resume Animation
  - Always on Top: On / Off
  - Settings
  - Test AI
  - Quit
- 隐藏主窗口后应用仍保留在托盘 / 状态栏
- 只有 Quit 会真正退出应用

### V0.4-alpha AI Provider 框架

- 增加独立设置窗口
- 支持选择 `mock`、`openai`、`gemini`、`deepseek`
- 支持配置：
  - Enable AI
  - Provider
  - API Key
  - Model
  - Base URL
  - Reply Style
- 默认 provider 为 `mock`
- 没有 API key 时不会崩溃，会回退到 mock 回复
- 真实 API 请求从 Rust command 发出，前端不直接 `fetch`
- 所有 provider 统一返回 `CompanionReply`
- API 错误会进入 `error` 状态并显示本地错误短句
- 请求只发送用户主动输入的文字，不读取屏幕、不上传文件、不上传系统信息

### V0.4-beta 稳定化

- 修复点击和拖拽冲突
- 真实 provider 请求增加约 20 秒 timeout
- 设置文件损坏或字段缺失时回退默认设置
- 设置保存使用临时文件替换，降低半写入风险
- Rust 端减少 panic 风险，错误尽量返回 `Result`
- 补充开源仓库文档、MIT License、CI 和 Release notes

## AI 配置

打开托盘菜单里的 Settings，填写 provider、model、base URL 和 API key。

设置会保存到系统 app config 目录，不会写入项目源码目录。不要把 API key 写进源码、README、commit 或日志。

| Provider | 默认模型 | 默认 endpoint / base URL | 说明 |
| --- | --- | --- | --- |
| mock | `mock-local` | 本地短句 | 默认启用，无需 key |
| GPT / OpenAI | `gpt-5.5` | `https://api.openai.com/v1/responses` | 使用 Responses API |
| Gemini | `gemini-2.5-flash` | `https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent` | 使用 `x-goog-api-key` |
| DeepSeek | `deepseek-v4-flash` | `https://api.deepseek.com/chat/completions` | 使用非 streaming chat completions |

真实 provider 共用同一套 companion prompt：短句、克制、原创，不模仿官方台词或歌词，不提供医疗、法律、金融等专业判断。切换 provider 时 Settings 会自动填入对应默认模型；Base URL 留空时使用上表默认 endpoint。

## V0.4-beta 验收清单

| 项目 | 预期结果 |
| --- | --- |
| 透明窗口 | 主桌宠窗口透明，无普通白色应用背景 |
| 设置窗口 | Settings 可以是不透明普通窗口 |
| 关闭主窗口 | 关闭主窗口只隐藏，不退出应用 |
| 托盘保活 | Hide 后托盘 / 状态栏图标仍存在 |
| 托盘唤回 | Show / Hide Pet 能隐藏和唤回主窗口 |
| 置顶切换 | Always on Top 菜单项能切换主窗口置顶 |
| 点击 | 单击桌宠显示气泡 |
| 拖拽 | pointer move 超过 5px 才开始拖动，拖动不触发气泡 |
| 状态机 | `talking` 和 `error` 约 3 秒后回到 `idle` |
| 暂停 | `paused` 停止桌宠动画 |
| 睡眠 | `sleeping` 可通过 Wake 恢复 `idle` |
| 托盘 tooltip | tooltip 随当前 pet state 更新 |
| 设置保存 | Save 后设置保存到系统 app config 目录 |
| API key | password input 不明文显示，不写入源码，不打印日志 |
| mock | 无网络、无 API key 时可用 |
| 真实 provider | OpenAI / Gemini / DeepSeek 失败时返回可读错误，不 panic |
| 请求超时 | 真实 AI 请求最多等待约 20 秒 |

## 常见问题

### 为什么看不到透明窗口？

主窗口本身是透明的，桌宠也没有白色背景。如果完全看不到窗口，先确认应用是否在托盘 / 状态栏里；如果被隐藏，点击托盘图标或使用 Show / Hide Pet 唤回。某些系统或远程桌面环境可能不完整支持透明窗口，需要在本机桌面环境测试。

### 为什么托盘图标不显示？

不同系统对托盘 / 菜单栏的显示规则不一样。macOS 通常显示在菜单栏右侧；Windows/Linux 可能被系统收进隐藏图标区域。当前托盘图标是原创像素星形占位，不使用角色图。

### 为什么真实 API 不返回？

检查 Settings 里的 Enable AI、Provider、API Key、Model 和 Base URL。没有 API key 时会自动回退 mock。网络错误、模型名错误、额度不足或 provider 返回非预期结构时，会显示错误或本地错误短句。V0.4-beta 使用普通非 streaming 请求，超时约 20 秒。

### 为什么关闭窗口后应用还在运行？

这是预期行为。主桌宠窗口关闭时会隐藏到托盘 / 状态栏，方便之后唤回。只有托盘菜单里的 Quit 会真正退出应用。

### 当前形象是不是最终素材？

不是。当前形象只是 V0.1 起沿用的原创 CSS/SVG 占位，用来验证窗口、状态机、托盘和 AI Provider 框架。后续可以替换为正式 PNG 序列帧、spritesheet、Live2D 或 Spine，但不会使用官方素材。

## 目录结构

```text
tomorin-companion/
├── README.md
├── package.json
├── index.html
├── vite.config.ts
├── tsconfig.json
├── src/
│   ├── App.tsx
│   ├── main.tsx
│   ├── components/
│   │   ├── DragHint.tsx
│   │   ├── MoodInput.tsx
│   │   ├── Pet.tsx
│   │   ├── PetVisual.tsx
│   │   ├── SettingsPanel.tsx
│   │   ├── SpeechBubble.tsx
│   │   └── StatusBadge.tsx
│   ├── pet/
│   │   ├── animationClips.ts
│   │   ├── animationTypes.ts
│   │   ├── petEvents.ts
│   │   ├── petReducer.ts
│   │   ├── petState.ts
│   │   └── usePetAnimation.ts
│   ├── ai/
│   │   ├── types.ts
│   │   ├── index.ts
│   │   └── providers/
│   │       ├── deepseek.ts
│   │       ├── gemini.ts
│   │       ├── mock.ts
│   │       └── openai.ts
│   ├── settings/
│   │   ├── defaultSettings.ts
│   │   ├── settingsTypes.ts
│   │   └── useSettings.ts
│   ├── tray/
│   │   ├── trayEvents.ts
│   │   └── trayTypes.ts
│   ├── lib/
│   │   ├── localLines.ts
│   │   ├── random.ts
│   │   └── text.ts
│   ├── styles/
│   │   ├── bubble.css
│   │   ├── global.css
│   │   ├── moodInput.css
│   │   ├── pet.css
│   │   └── settings.css
│   └── vite-env.d.ts
└── src-tauri/
    ├── tauri.conf.json
    ├── Cargo.toml
    ├── build.rs
    ├── capabilities/
    │   └── default.json
    └── src/
        ├── ai.rs
        ├── commands.rs
        ├── lib.rs
        ├── main.rs
        ├── settings.rs
        └── tray.rs
```

## 后续路线

完整计划见 [ROADMAP.md](ROADMAP.md)。

| 版本 | 内容 |
| --- | --- |
| V0.5 | 情绪日记 |
| V0.6 | 情绪星图 |
| V0.7 | 正式 PNG 序列帧 / spritesheet |
| V0.8 | Live2D 或 Spine 可选渲染器 |
| V0.9 | 更安全的 API key 存储 |
| V1.0 | 打包发布 |

## 版本记录

见 [CHANGELOG.md](CHANGELOG.md)。

## License

MIT License. See [LICENSE](LICENSE).
