# Tomorin Companion v0.4-beta

V0.4-beta is a stabilization release for the V0.4-alpha system framework.

This release does not replace the pet visual and does not add official assets. The current CSS/SVG character remains an original placeholder for testing window behavior, state transitions, tray integration, settings, and AI provider plumbing.

## Highlights

- Stabilized click and drag handling.
- Added timeout handling for real AI provider requests.
- Added fallback behavior for missing or damaged settings files.
- Reduced Rust panic risk in app startup and provider paths.
- Added MIT License, CHANGELOG, ROADMAP, release notes, and CI workflow.

## Included From v0.4-alpha

- Expanded pet state machine.
- Tray / status bar menu.
- Settings window.
- Mock/OpenAI/Gemini/DeepSeek provider framework.
- Rust-side AI requests through Tauri commands.
- Transparent always-on-top pet window.

## AI Provider Notes

- Default provider remains `mock`.
- `mock` works without network and without API key.
- Real provider requests are sent from Rust, not from the React frontend.
- Missing API keys fall back to mock behavior.
- API keys are not hardcoded and should not be committed.

## Copyright And Asset Notes

- Non-official fan-made project.
- No official images, lyrics, lines, voices, Live2D models, or protected materials are included.
- Current pet visual is an original CSS/SVG placeholder, not final production art.

## Verification

Local checks used for this release:

```bash
npm run build
cd src-tauri && cargo check
```
