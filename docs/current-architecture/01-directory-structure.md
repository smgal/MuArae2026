# 디렉토리 구조와 파일 역할

## 1. 저장소 최상위 구조

```text
SMG_MuArae2026/
├── .github/workflows/          # GitHub Pages용 WASM 빌드·배포 자동화
├── avej-game/                  # 실제 Rust + Bevy 게임 패키지
│   ├── assets/                 # 런타임/내장 자산과 원본 맵 데이터
│   ├── docs/                   # 게임 패키지 내부의 과거 분석 문서
│   ├── scripts/                # 단일 맵 변환 스크립트의 이전 위치
│   ├── tools/                  # Pascal 맵 변환 도구
│   ├── src/                    # 게임 소스
│   ├── Cargo.toml              # Rust 패키지와 Bevy 의존성
│   ├── index.html              # Trunk/WASM 진입 HTML
│   └── COMMANDS.md             # 개발 명령 참고
├── docs/                       # 현재 개발 계획과 이 아키텍처 문서
│   └── current-architecture/   # 현재 코드 기준 구조 문서
├── reference/                  # 원작 분석과 기술 선택 기록
├── AGENTS.md                   # 저장소 작업 지침
├── BUILD.md                    # 빌드 가이드
└── README.md                   # 프로젝트 소개와 배포 링크
```

```mermaid
flowchart TD
    Repo["저장소 루트"] --> Game["avej-game\n실행 가능한 Rust 패키지"]
    Repo --> Docs["docs\n현재 개발 문서"]
    Repo --> Ref["reference\n원작 분석·결정 기록"]
    Repo --> CI[".github/workflows\n웹 배포"]

    Game --> Src["src\nRust 코드"]
    Game --> Assets["assets\n폰트·BMP·맵"]
    Game --> Tools["tools / scripts\n맵 변환"]
    Game --> Web["index.html\nTrunk 진입점"]

    Ref -. 근거 .-> Src
    Tools --> Assets
    Assets --> Src
    Src --> Web
```

## 2. `src` 모듈 구조

```text
avej-game/src/
├── main.rs                     # App 생성, Bevy 플러그인과 GamePlugin 장착
├── components/                 # Entity에 부착하는 ECS 데이터
│   ├── player.rs               # Player, TilePosition, Direction, 능력치
│   ├── npc.rs                  # Npc, NpcId, NPC 애니메이션 표
│   ├── items.rs                # Item, Inventory, MapEntity
│   └── focus.rs                # FocusType, FocusTarget, FocusCache
├── core/                       # 게임 전역 구성과 시스템 조립
│   ├── mod.rs                  # GamePlugin과 전체 시스템 등록
│   ├── config.rs               # 창, 타일 크기, FPS, 테마 상수
│   ├── game_state.rs           # GameState 열거형
│   ├── theme.rs                # 색상 테마와 팔레트
│   └── tiles.rs                # 타일 범위와 이동/시야 속성
├── maps/                       # 맵별 규칙과 이벤트 스크립트
│   ├── mod.rs                  # MapScript, CurrentMapScript, 트리거 디스패치
│   ├── map01.rs                # 아파트 맵 데이터·이벤트·대화
│   ├── map02.rs                # 방 맵 데이터·이벤트
│   └── map03.rs                # 사막 맵 데이터·이벤트 골격
├── resources/                  # World 전역에서 공유하는 ECS 리소스
├── systems/                    # 재사용 가능한 게임/렌더링 시스템
├── ui/                         # Bevy UI 레이아웃과 표시 시스템
└── utils/                      # BMP 디코더 등 기반 유틸리티
```

```mermaid
flowchart LR
    Main["main.rs"] --> Core["core"]
    Core --> Components["components"]
    Core --> Resources["resources"]
    Core --> Systems["systems"]
    Core --> Maps["maps"]
    Core --> UI["ui"]

    Maps --> Resources
    Maps --> Components
    Maps --> Systems
    Maps --> UI

    Systems --> Components
    Systems --> Resources
    Systems --> Utils["utils"]
    Systems --> UI

    UI --> Components
    UI --> Resources
```

화살표는 대표적인 Rust 모듈 의존 방향이다. `core::GamePlugin`은 다른 모듈을 조립하는 composition root 역할을 한다.

## 3. `components/` 파일별 역할

| 파일 | 핵심 타입 | 역할 |
|---|---|---|
| `components/mod.rs` | `MainCamera` | Component 모듈 공개와 메인 맵 카메라 마커 |
| `components/player.rs` | `Player` | 플레이어 마커, 이름, 현재 미사용 이동 누적값 |
|  | `TilePosition` | 배열형 맵 좌표 `(x, y)`; 플레이어·NPC·타일이 공유 |
|  | `Direction` | Down/Right/Up/Left와 타일 델타 변환 |
|  | `InputDirection` | 마지막 입력 방향을 월드 벡터로 보존 |
|  | `PlayerAbility` | STR/INT/DEX/CHA/LUC; 현재 플레이 규칙에서는 미사용 |
|  | `PlayerParameter` | HP/MP/Gold; 상태 UI가 읽음 |
| `components/npc.rs` | `Npc`, `NpcId` | NPC 데이터와 맵별 대화 personal ID |
|  | `NpcSpriteAnimation` | NPC별 애니메이션 위상 |
|  | `FACE_TABLE`, `ANIME_TABLE` | 원작 캐릭터 프레임 선택 테이블 |
| `components/items.rs` | `Item`, `Inventory` | 플레이어 소지품 데이터와 CRUD 메서드 |
|  | `MapEntity` | 맵 전환 시 제거할 타일/NPC/그림자 마커 |
| `components/focus.rs` | `FocusType` | None/Look/Search/Talk/Action/Open 분류 |
|  | `FocusTarget` | 현재 프레임에서 강조할 타일 후보 |
|  | `FocusCache` | 선택된 타겟·이벤트 ID·NPC ID의 Resource 캐시 |

## 4. `core/` 파일별 역할

| 파일 | 역할 | 현재 상태 |
|---|---|---|
| `core/mod.rs` | `GamePlugin`, Resource 삽입, 시스템 스케줄 등록 | **실행 경로의 중심** |
| `core/config.rs` | 800×600 창, 28×32 타일, 60Hz FixedUpdate, 색상 설정 | **실행 경로** |
| `core/tiles.rs` | 타일 ID 범위와 이동/시야/Look 가능 판정 | **실행 경로** |
| `core/theme.rs` | Green/White/Vermilion 색상과 UI/포커스 팔레트 | **실행 경로** |
| `core/game_state.rs` | `MainMenu`, `InGame`, `Dialogue`, `Inventory`, `Paused` | **정의됨, 미등록** |
| `core/constants.rs` | 옮겨진 상수에 대한 안내만 남음 | **레거시 골격** |

## 5. `resources/` 파일별 역할

| 파일 | 핵심 데이터 | 소비자 |
|---|---|---|
| `map_data.rs` | `MapData`, `MapEvent`, `NPCSpawn`, `EventType` | 렌더러, 충돌, 포커스, 맵 스크립트 |
| `event_state.rs` | `EventFlags`, `ActiveEvents` | 맵별 이벤트 분기; `ActiveEvents`는 현재 미사용 |
| `time_events.rs` | `TimeEvents`, `TimeEvent` | 맵 트리거 디스패처와 `MapScript` |
| `tile_sheet.rs` | `TileSheet` 이미지 핸들과 타일 rect 계산 | 타일·플레이어·NPC 렌더링 |
| `screen_color.rs` | `ScreenColorMask`와 팔레트 | 렌더러와 UI 로그 |
| `item_registry.rs` | 아이템 ID → 이름/설명 | 인벤토리 UI |
| `save_data.rs` | 직렬화 가능한 저장 스키마 | 저장/로드 시스템 |
| `map_transition.rs` | 목표 맵 ID와 목표 좌표 | Map01 및 로드 시스템이 예약; 처리기는 미연결 |
| `dialogue_state.rs` | 대화 대상 Entity와 입력 문자열 | 현재 미등록·미사용 |
| `talk_data.rs` | 함수형 Map01 키워드 응답 | 현재 주 대화 경로는 `MapScript::on_talk` 사용 |

## 6. `systems/` 파일별 역할

### 게임플레이 시스템

| 파일 | 역할 | 연결 상태 |
|---|---|---|
| `player_movement.rs` | 키보드 방향 읽기, 타일 이동, 충돌 사전 판정 | FixedUpdate 등록 |
| `collision.rs` | 플레이어 중심 타일이 이동 가능할 때 `TilePosition` 동기화; `Transform` 되돌림이나 NPC 재검사는 하지 않음 | Update 등록 |
| `focus_system.rs` | 플레이어 전방 타일에서 상호작용 대상 선택 | Update 등록 |
| `focus_highlight.rs` | FocusTarget을 반투명 색상 사각형으로 표시 | Update 등록 |
| `inventory.rs` | 아이템 Add/Remove/Use/Clear 큐 처리 | Update 등록 |
| `save_load_system.rs` | F5 저장, F6 로드 예약, 인벤토리/방향 복원 | Update 등록 |
| `map_transition.rs` | 맵 제거·JSON 로드·재렌더 및 포탈 감지 | 구현됨, 현재 미등록 |
| `event_manager.rs` | 특정 위치 이벤트 검색 도우미 | 이전 이벤트 시스템의 잔재 |
| `action_system.rs` | 직접 트리거 방식으로 대체되었다는 주석 | 골격 |
| `input_system.rs` | ESC 시 프로세스 종료 | Update 등록 |

### 렌더링 시스템

| 파일 | 역할 | 연결 상태 |
|---|---|---|
| `tile_sheet_loader.rs` | 내장 `tiles1bit.bmp`를 Bevy `Image`로 생성 | Startup 등록 |
| `object_sheet_loader.rs` | `object.bmp` 디코딩과 `ObjectSheet` 생성 | 구현됨, 현재 미등록 |
| `map_renderer.rs` | 카메라/타일/플레이어/NPC 스폰, 타일 갱신 | Startup + Update |
| `player_sprite.rs` | 시간에 따른 플레이어 rect 선택 | Update 등록 |
| `npc_sprite.rs` | NPC별 rect·애니메이션 프레임과 LOS 단계별 밝기 선택 | Update 체인 등록 |
| `tile_animation.rs` | 일부 벽 타일 21~26 순환 애니메이션 | Update 등록 |
| `visibility.rs` | 15×15 `ProcessMap` 타일 마스크와 NPC Bresenham 3-ray LOS를 별도 계산 | Update 체인 등록 |
| `shadow.rs` | 보이는 차폐 타일에서 플레이어 반대 방향 그림자를 만들고 Entity·Mesh 재사용 | Update 체인 등록 |
| `camera.rs` | 메인 카메라를 플레이어 위치에 즉시 맞춤 | Update 등록 |
| `original_image_display.rs` | 원본 BMP 전체 표시 테스트 | 구현됨, 현재 미등록 |

## 7. `maps/`의 역할

```mermaid
classDiagram
    class MapScript {
        <<trait>>
        +on_load(World)
        +on_unload(World)
        +on_event(World, EventType, event_id)
        +on_talk(World, npc_id, question)
    }
    class Map01Script
    class Map02Script
    class Map03Script
    class CurrentMapScript {
        +boxed_map_script
    }
    MapScript <|.. Map01Script
    MapScript <|.. Map02Script
    MapScript <|.. Map03Script
    CurrentMapScript o-- MapScript
```

| 파일 | 역할 |
|---|---|
| `maps/mod.rs` | `MapScript` 인터페이스, 현재 스크립트 Resource, Map01 초기화, 모든 입력·시간·On 트리거 수집과 디스패치, 공통 문자→타일 변환 |
| `maps/map01.rs` | 현재 시작 맵. WideString 맵, 이벤트 목록, NPC 목록, 퀘스트/열쇠/문/대화 규칙 |
| `maps/map02.rs` | 방 맵. TV, 리모콘, 문 이벤트 구현. 현재 전환 처리와 연결되지 않음 |
| `maps/map03.rs` | 사막 맵. 일부 액션과 시간 이벤트 구현. 복귀 전환 TODO 존재 |

## 8. `ui/` 파일별 역할

| 파일 | 역할 |
|---|---|
| `ui/layout.rs` | 좌측 ActionLog/Map/Status, 우측 Console/버튼의 2열 레이아웃 생성 |
| `ui/camera.rs` | UI의 Map View 실제 픽셀 사각형을 메인 카메라 Viewport로 적용 |
| `ui/console.rs` | `ConsoleLog`, `ActionLog`, 메시지 색상, 증분 렌더, 스크롤 |
| `ui/input.rs` | 여섯 버튼과 `UiActionQueue` 연결 |
| `ui/status.rs` | `PlayerParameter` 변경 시 이름/HP/MP 텍스트 갱신 |
| `ui/inventory.rs` | I 키로 오버레이 생성·제거, 아이템 이름/설명 표시 |
| `ui/dialogue.rs` | 대화 UI 예정임을 나타내는 골격; `ui/mod.rs`에도 등록되지 않음 |

## 9. 자산과 맵 데이터 구조

```text
avej-game/assets/
├── fonts/
│   └── NotoSansKR-Regular.ttf  # UI 한글 폰트
├── sprites/tiles/
│   ├── tiles1bit.bmp           # 타일 및 캐릭터 프레임의 주 시트
│   ├── object.bmp              # 별도 오브젝트 시트 실험
│   ├── han1bit.bmp             # 원작 한글 비트맵 자산
│   └── JumpRevolution*.jpg     # 참조 이미지
└── maps/
    ├── map01.pas ...           # 원작/복사된 Pascal 맵 소스
    ├── map_COSBEL01.pas
    ├── UTileMap.pas
    └── map02.json              # 변환 파이프라인의 현재 단일 JSON 산출물
```

현재 맵 데이터에는 두 경로가 공존한다.

```mermaid
flowchart LR
    Pascal["Pascal map*.pas"] --> Converter["Python converter"]
    Converter --> Json["JSON MapData"]
    Json --> JsonLoader["systems::map_loader"]

    RustMap["maps/map01.rs 등\nWideString + 이벤트 상수"] --> MapScript["MapScript::on_load"]
    MapScript --> LiveMapData["실행 중 MapData"]

    JsonLoader -. 현재 주 시작 경로 아님 .-> LiveMapData
```

현재 시작 맵은 Rust 코드 기반 경로를 사용한다. JSON 로더는 맵 전환 시스템에만 참조되지만 그 시스템 자체가 앱에 등록되지 않았다.

## 10. 파일 배치 규칙

현재 구조를 유지한다면 새 코드는 다음 기준으로 배치한다.

- Entity 하나의 속성이면 `components/`에 둔다.
- World 전체가 공유하는 단일 상태면 `resources/`에 둔다.
- 데이터를 매 프레임 또는 이벤트 시점에 변환하는 로직이면 `systems/`에 둔다.
- 특정 맵의 이야기·이벤트·NPC 대화 규칙이면 `maps/mapNN.rs`에 둔다.
- Bevy UI Node 생성과 UI 표시 갱신이면 `ui/`에 둔다.
- 여러 하위 시스템을 조립하고 스케줄에 등록하면 `core/mod.rs`에 둔다.
- 파일 포맷 디코딩처럼 게임 의미를 모르는 기반 함수는 `utils/`에 둔다.

```mermaid
flowchart TD
    NewCode{"새 코드의 책임"}
    NewCode -->|Entity별 데이터| C["components/"]
    NewCode -->|전역 공유 상태| R["resources/"]
    NewCode -->|프레임·이벤트 처리| S["systems/"]
    NewCode -->|맵별 이야기 규칙| M["maps/"]
    NewCode -->|UI 구성·표시| U["ui/"]
    NewCode -->|앱 조립·등록| K["core/"]
    NewCode -->|포맷·기반 유틸| X["utils/"]
```

## 11. 구조상 주의할 경계

- `TilePosition`은 플레이어, NPC, 타일 Entity가 함께 사용한다. 타일 전용 Query는 `(With<MapEntity>, Without<Npc>)`처럼 NPC를 명시적으로 제외하고, 플레이어와 NPC Query도 각각 마커 필터를 붙인다.
- `MapEntity`에는 타일, NPC, 그림자가 포함되지만 플레이어는 포함되지 않는다. 전환 시 플레이어 보존 의도가 반영된 구조다.
- `CurrentMapScript`는 `Box<dyn MapScript>`라서 맵별 구체 타입을 직접 Query할 수 없다. 교체와 호출은 Resource를 통해 수행한다.
- `maps/mod.rs`의 트리거 처리기는 `&mut World`를 받는 exclusive system이다. 일반 SystemParam 기반 함수보다 강한 접근 권한을 갖는다.
- `resources/talk_data.rs`와 `MapScript::on_talk`는 서로 다른 대화 접근법이다. 현재 주 실행 경로는 후자다.
- `systems/map_loader.rs`의 JSON 경로와 `maps/mapNN.rs`의 코드 경로는 아직 단일 맵 저장소로 통합되지 않았다.
