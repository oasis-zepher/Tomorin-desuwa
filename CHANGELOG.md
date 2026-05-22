# Changelog

All notable changes to Tomorin Companion are documented here.

## v0.4-beta

Stability pass for daily trial use.

- Completed GPT/OpenAI, Gemini, and DeepSeek request wiring with provider defaults.
- Added provider response parsing and readable provider error messages.
- Fixed click and drag conflict on the pet surface.
- Kept click behavior limited to real clicks; drag no longer triggers speech bubbles.
- Added timeout handling for real AI provider requests.
- Added settings fallback for missing or damaged local settings files.
- Improved settings save behavior with temporary-file replacement.
- Reduced panic risk in Rust app startup and provider paths.
- Added repository docs, release notes, MIT License, and CI workflow.

## v0.4-alpha

Core system framework for the companion app.

- Added expanded pet state machine.
- Added tray / status bar integration.
- Added settings window.
- Added AI Provider framework for `mock`, `openai`, `gemini`, and `deepseek`.
- Kept real AI requests on the Rust side through Tauri commands.
- Preserved the original CSS/SVG placeholder pet visual.
