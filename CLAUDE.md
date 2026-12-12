# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Language

Respond in Korean (한국어). 기술 용어는 영어를 혼용하되 문장 구조는 한국어로 작성한다. (from `.cursorrules`)

## What this is

2005년 Delphi/Pascal로 제작된 Win32 게임 **AVEJ**를 **Rust + Bevy 0.18**로 포팅하는 프로젝트. 타일 기반 2D 어드벤처 게임으로, 웹(WASM)으로 배포됨: https://smgal.github.io/MuArae2026/

포팅 시 Delphi 로직을 그대로 옮기기보다 Rust/Bevy 관용구(ECS, `SystemParam`, query filter)를 우선한다. core 로직에서는 `unwrap()`/`expect()`보다 `Result`/`Option` 처리를 선호.

## Repository layout

- The git root is `SMG_MuArae2026/`, but **the actual Rust crate lives in `avej-game/`**. All `cargo` commands must run from `avej-game/`. (Note: `BUILD.md`/`COMMANDS.md` reference an outdated `PlanModeTest/` path — the real root is `SMG_MuArae2026/`.)
- `reference/REF_win32-game-avej-prototype/` is a **git submodule** holding the original Win32/Delphi source — **read-only**, used for reference when porting (`.pas` files describe original rendering/BMP/tile logic).
- `reference/*.md` and `docs/*.md` are analysis & decision records.
- `avej-game/assets/maps/*.pas` are the original Delphi map definitions; ported maps live in `avej-game/src/maps/`.

## Build / run

All commands from `avej-game/`:

```bash
cargo run                    # debug run
cargo run --release          # optimized run
cargo build --release
cargo fmt
cargo clippy                 # keep code clippy-clean
cargo test                   # (no tests exist yet)
```

Web build (matches CI) uses [Trunk](https://trunkrs.dev/) targeting `wasm32-unknown-unknown`:

```bash
trunk build --release --public-url "/MuArae2026/"   # output in avej-game/dist
trunk serve                                          # local web dev
```

Pushing to `main` triggers `.github/workflows/deploy-web.yml`, which trunk-builds and deploys `avej-game/dist` to the `gh-pages` branch. CI sets `RUSTFLAGS="-C codegen-units=1"` and `CARGO_INCREMENTAL=0` to avoid OOM.

## Core Pillars (절대 훼손 금지)

모든 UI·렌더링·입력 변경은 [`docs/00-core-pillars.md`](docs/00-core-pillars.md)의 핵심 요소를 반드시 지켜야 한다:
- **단색 레트로 CRT 미학** (1비트 타일 정수 스케일, 단색 CRT 팔레트, 최소 강조색)
- **부드러운 그림자 가림처리 기반 시야 체크** (창문 투과, NPC 3-ray 시선 감쇠, 맵 시야 몰입감 우선)
- **최소한의 액션 버튼**으로 보기/찾기/대화/액션/장비 사용 수행
- **통합 서사·키워드 대화·책 열람** 및 **손에 든 물건 중심 상태 표시**
- **공식 폰트 고정**: `avej-game/assets/fonts/DungGeunMo.ttf`, **`font_size: 16.0` 고정**

## Architecture

**Single plugin entry.** `main.rs` only sets up `DefaultPlugins` (window, nearest-filter images, `AssetMetaCheck::Never`) and adds `GamePlugin`. **All resources and systems are registered in [`src/core/mod.rs`](avej-game/src/core/mod.rs) `GamePlugin::build`** — this is the map of the whole game; read it first to find where a system runs.

**Module roles** (`src/`):
- `core/` — `GamePlugin`, `config` (window size, `TILE_WIDTH/HEIGHT`, `TARGET_FPS`), constants, theme, tile/game-state defs.
- `components/` — pure ECS data (`Player`, `Npc`, `Inventory`, `FocusCache`, `TilePosition`, …).
- `resources/` — global state (`MapData`, `ItemRegistry`, `TimeEvents`, `EventFlags`, `MapTransition`, `ScreenColorMask`, save data).
- `systems/` — game logic (movement, collision, sprite update, shadow/visibility, focus, tile animation, save/load, map rendering).
- `ui/` — Bevy-UI panels (console/action log, status, inventory, input buttons, camera viewport). UI buttons enqueue `ButtonAction`s into `UiActionQueue`.
- `maps/` — per-map scripts (see below).
- `utils/bmp_loader.rs` — ports the original Win32 BMP decoder (1-bit/24-bit → RGBA).

**Map scripting (`src/maps/`).** The `MapScript` trait (`on_load` / `on_unload` / `on_event` / `on_talk`) defines per-map behavior; the active script is held in the `CurrentMapScript` resource. Concrete maps are `map01.rs`, `map02.rs`, `map03.rs`. Map layouts are written as ASCII art and converted to tile IDs via `char_to_tile_id` in `maps/mod.rs`; `load_map_data_common` parses ASCII + event/NPC tuples into the `MapData` resource.

**Trigger flow.** `handle_map_triggers_exclusive` (an **exclusive system** with `&mut World`, runs in `PreUpdate` so map data updates before render/shadow systems) collects triggers from: player-position changes (`On`), keyboard + `UiActionQueue` buttons (Look/Talk/Search/Action via focus), and `TimeEvents`. It then dispatches each to the current `MapScript`. Keyboard maps: A/Enter/Space = universal action on the focused target; W=talk, S=search, R=read. Exclusive systems are used wherever scripts need full `&mut World` access.

**Asset embedding for WASM.** Binary assets (e.g. `tiles1bit.bmp`) are baked into the binary with `include_bytes!` so they work in the browser; `index.html` also `copy-dir`s `assets/` for runtime-loaded files. The tile sheet is 14×16 px per tile in the BMP, rendered at 28×32 (2× scale), 18 tiles per row.

## Conventions

- New systems must be registered in `GamePlugin::build` (or the relevant `mod.rs`) — easy to forget; nothing runs otherwise.
- New modules must be added to their parent `mod.rs`.
- Components are pure data (structs/enums), no logic.
