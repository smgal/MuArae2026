# 핵심 상태와 ECS 리소스

> 기준: 현재 `avej-game` Rust/Bevy 코드. 이 문서는 설계 의도가 아니라 `main.rs`와
> `GamePlugin::build`에서 실제로 구성되는 런타임을 설명한다.

## 1. 한눈에 보는 결론

이 프로젝트의 현재 상태 관리는 Bevy의 `States` 상태 머신보다 **ECS 리소스와 컴포넌트**에
의존한다.

- 앱의 조립 지점은 [`main.rs`](../../avej-game/src/main.rs#L13-L32)와
  [`GamePlugin::build`](../../avej-game/src/core/mod.rs#L23-L98)이다.
- `GameState`는 `MainMenu`, `InGame`, `Dialogue`, `Inventory`, `Paused`를 선언하지만,
  앱에 `init_state::<GameState>()` 또는 동등한 등록이 없다. 따라서 현재 실행 경로에는
  `State<GameState>` 기반 상태 전환이나 상태별 시스템 실행 조건이 없다.
- 실제 월드 상태의 중심은 `MapData`, 플레이어 엔티티의 컴포넌트, `CurrentMapScript`,
  `EventFlags`, `TimeEvents`, `FocusCache`다.
- `SaveData`는 `Resource`를 derive하지만 현재 ECS 월드에 상시 삽입되지 않는다. F5 저장 시
  함수 안에서 임시 값으로 만들어 JSON으로 직렬화하는 스키마 역할을 한다.
- `MapTransition`은 리소스로 등록되고 전환 요청도 들어오지만, 그 요청을 소비하는
  `map_transition_system`은 `GamePlugin`에 등록되어 있지 않다.

Rust/Bevy에는 전통적인 의미의 “class”가 없으므로, 이 문서에서 주요 클래스에 해당하는
대상은 `struct`, `enum`, `trait`, Bevy `Resource`, Bevy `Component`다.

## 2. 앱 조립과 초기화

`main()`은 Bevy 기본 플러그인을 설정한 뒤 `GamePlugin` 하나를 추가한다. 게임 자체의
리소스 삽입과 시스템 등록은 모두 `GamePlugin::build`에 모여 있다.

```mermaid
flowchart TD
    Main["main()"] --> Defaults["DefaultPlugins"]
    Defaults --> Window["WindowPlugin: 800 x 600"]
    Defaults --> Image["ImagePlugin: nearest sampling"]
    Defaults --> Asset["AssetPlugin: meta check disabled"]
    Main --> GamePlugin["GamePlugin"]
    GamePlugin --> Resources["초기 리소스 삽입"]
    GamePlugin --> Schedules["시스템 스케줄 등록"]

    subgraph StartupChain["Startup - 명시적으로 chain 적용"]
        direction TB
        LoadTiles["load_tile_sheet"] --> LoadItems["load_item_registry_system"]
        LoadItems --> SetupUI["setup_ui_layout_system"]
        SetupUI --> InitialMap["setup_initial_map_exclusive"]
        InitialMap --> RenderMap["setup_map_system"]
    end

    Schedules --> StartupChain
    InitialMap --> MapData["MapData 생성 및 Map01 데이터 기록"]
    InitialMap --> Script["CurrentMapScript = Map01Script"]
    RenderMap --> Entities["카메라, 타일, 플레이어, NPC 생성"]
```

Startup의 다섯 시스템만 `.chain()`으로 순서가 보장된다
([`core/mod.rs:34-44`](../../avej-game/src/core/mod.rs#L34-L44)). 그 밖의 같은 스케줄에
등록된 튜플 시스템 사이에는 이 파일에서 명시적 `.before()`, `.after()`, `.chain()`을
부여하지 않았다. 아래 그림은 **등록된 스케줄 그룹**을 나타내며, `Update` 내부의 세로
나열을 실행 순서로 해석하면 안 된다.

```mermaid
flowchart LR
    subgraph FixedUpdate["FixedUpdate"]
        Move["player_input_system"]
    end

    subgraph PreUpdate["PreUpdate"]
        Trigger["handle_map_triggers_exclusive"]
    end

    subgraph Update["Update"]
        Camera["camera_follow_player_system"]
        Inventory["inventory_system / inventory_ui_system"]
        SaveLoad["restore / save / load"]
        Visuals["NPC / shadow / visibility / animation"]
        Focus["focus detection / highlight"]
        TileSync["update_map_tiles_system"]
        CollisionSprite["collision / player sprite"]
        Logs["console / action log"]
        StatusInput["status / input UI / ESC"]
    end

    subgraph PostUpdate["PostUpdate"]
        Viewport["update_camera_viewport"]
    end
```

## 3. 핵심 파일과 역할

| 파일 | 현재 역할 | 런타임 연결 상태 |
|---|---|---|
| [`src/main.rs`](../../avej-game/src/main.rs#L13-L32) | Bevy `App`, 창/이미지/에셋 플러그인, `GamePlugin` 구성 | 실행 진입점 |
| [`src/core/mod.rs`](../../avej-game/src/core/mod.rs#L21-L98) | 프로젝트 리소스 삽입과 전체 시스템 스케줄 등록 | 핵심 composition root |
| [`src/core/game_state.rs`](../../avej-game/src/core/game_state.rs#L1-L12) | `GameState` 후보 상태 선언 | 정의만 됨; 앱 상태로 미등록 |
| [`src/core/config.rs`](../../avej-game/src/core/config.rs#L1-L41) | 창 크기, 타일 크기, FPS, 이동 속도, 기본 테마 상수 | 여러 시스템에서 직접 참조 |
| [`src/core/theme.rs`](../../avej-game/src/core/theme.rs#L12-L118) | `ScreenColor`, `ThemePalette`와 테마별 색상 계산 | `ScreenColorMask` 생성과 UI/포커스 색상에 사용 |
| [`src/core/tiles.rs`](../../avej-game/src/core/tiles.rs#L7-L88) | 타일 ID 범위와 이동/시야 통과/조사 가능 속성 판정 | 충돌·가시성·그림자·포커스의 규칙 기반 |
| [`src/resources/mod.rs`](../../avej-game/src/resources/mod.rs#L1-L26) | 리소스 모듈 선언 및 일부 타입 재수출 | `DialogueState`, `SaveData` 재수출은 주석 처리됨 |
| [`src/resources/map_data.rs`](../../avej-game/src/resources/map_data.rs#L49-L105) | 논리 맵, 이벤트, NPC 스폰 데이터와 타일 접근 API | Startup에서 생성, 다수 시스템의 중심 데이터 |
| [`src/maps/mod.rs`](../../avej-game/src/maps/mod.rs#L5-L77) | `MapScript`, `CurrentMapScript`, `LastTriggerTile`, 초기 Map01 로드 | 현재 맵 이벤트 디스패치의 중심 |
| [`src/resources/event_state.rs`](../../avej-game/src/resources/event_state.rs#L4-L59) | 영속 이벤트 플래그와 활성 이벤트 목록 | `EventFlags`는 사용 중, `ActiveEvents`는 등록만 됨 |
| [`src/resources/time_events.rs`](../../avej-game/src/resources/time_events.rs#L14-L116) | 20 Hz 논리 틱과 예약 시간 이벤트 | Map01/02/03 스크립트와 트리거 시스템이 사용 |
| [`src/resources/screen_color.rs`](../../avej-game/src/resources/screen_color.rs#L11-L38) | 현재 테마, 팔레트, 스프라이트 틴트 | 렌더링 및 로그/포커스 UI가 사용 |
| [`src/resources/tile_sheet.rs`](../../avej-game/src/resources/tile_sheet.rs#L7-L45) | 타일 시트 이미지와 타일 ID→rect 계산 | Startup 로더가 동적으로 삽입 |
| [`src/resources/item_registry.rs`](../../avej-game/src/resources/item_registry.rs#L4-L49) | 아이템 ID별 표시 이름/설명 | Startup에서 기본 데이터 등록, 인벤토리 UI가 조회 |
| [`src/resources/map_transition.rs`](../../avej-game/src/resources/map_transition.rs#L3-L21) | 목표 맵 ID/위치를 담는 단일 전환 요청 슬롯 | 등록·생산됨; 실제 소비 시스템은 미등록 |
| [`src/components/player.rs`](../../avej-game/src/components/player.rs#L3-L90) | 플레이어 식별, 타일 위치, 방향, 입력 방향, 능력치/파라미터 | 플레이어 엔티티에 부착 |
| [`src/components/items.rs`](../../avej-game/src/components/items.rs#L4-L65) | `MapEntity`, `Item`, `Inventory` | 맵 정리 표식과 플레이어 소지품 상태 |
| [`src/components/focus.rs`](../../avej-game/src/components/focus.rs#L3-L34) | 포커스 타겟/타입/하이라이트와 `FocusCache` | 포커스 판정 및 액션 디스패치에 사용 |
| [`src/ui/console.rs`](../../avej-game/src/ui/console.rs#L29-L160) | `ConsoleLog`, `ActionLog` 및 공통 `LogData` | 맵 스크립트 결과와 시스템 메시지 저장 |

## 4. 상태는 어디에 저장되는가

현재 상태는 세 층으로 나뉜다.

1. **리소스 상태**: 월드 전체에 하나뿐인 맵, 이벤트 플래그, 시간 이벤트, 포커스,
   액션 큐, 로그 등.
2. **엔티티 상태**: 플레이어의 위치·방향·스탯·인벤토리와 NPC/타일 컴포넌트.
3. **파일 스냅샷**: F5를 누른 순간 일부 상태를 복사해 만든 `SaveData` JSON.

```mermaid
classDiagram
    class MapData {
        +u32 map_id
        +u32 width
        +u32 height
        +Vec tiles
        +Vec events
        +Vec npcs
    }
    class CurrentMapScript {
        +boxed_map_script
    }
    class MapScript {
        <<trait>>
        +on_load(World)
        +on_unload(World)
        +on_event(World, EventType, id)
        +on_talk(World, npc_id, question)
    }
    class EventFlags {
        +HashMap flags
    }
    class TimeEvents {
        +Vec events
        +u64 current_tick
        +f32 accumulator
    }
    class FocusCache {
        +last_target
        +focus_type
        +event_id
        +npc_id
    }
    class PlayerEntity {
        +Player
        +Transform
        +TilePosition
        +Direction
        +Inventory
        +PlayerParameter
    }
    class SaveData {
        +u32 version
        +u32 map_id
        +player
        +inventory
        +event_flags
        +map_changes
    }

    CurrentMapScript o-- MapScript : owns
    PlayerEntity ..> MapData : movement checks map bounds
    FocusCache ..> MapData : points into current map
    SaveData ..> MapData : snapshots map_id only
    SaveData ..> EventFlags : snapshots flags
    SaveData ..> PlayerEntity : snapshots selected fields
```

### 4.1 `MapData`: 논리 맵의 단일 원본

`MapData`는 `map_id`, 크기, `tiles[y][x]`, 이벤트 목록, NPC 스폰 목록을 가진다
([`map_data.rs:49-64`](../../avej-game/src/resources/map_data.rs#L49-L64)). 이동, 충돌,
포커스, 시야, 그림자, 타일 갱신, 저장 시스템이 이 리소스를 읽는다.

초기 생성 과정은 다음과 같다.

```mermaid
sequenceDiagram
    participant Startup as Startup chain
    participant Initial as setup_initial_map_exclusive
    participant MD as MapData resource
    participant Script as Map01Script
    participant Render as setup_map_system

    Startup->>Initial: 실행
    Initial->>MD: MapData::default() 삽입
    Initial->>Script: on_load(world)
    Script->>MD: 타일, 이벤트, NPC, width, height 기록
    Initial->>Initial: CurrentMapScript에 Map01Script 저장
    Startup->>Render: 다음 chained system 실행
    Render->>MD: 완성된 맵 데이터 읽기
    Render->>Render: 타일, 플레이어, NPC 생성
```

현재 주의점은 `map_id`다. `MapData::default()`의 숫자 필드는 `0`이고, Map01이 호출하는
`load_map_data_common`은 `tiles`, `events`, `npcs`, `width`, `height`만 덮어쓴다
([`maps/mod.rs:320-327`](../../avej-game/src/maps/mod.rs#L320-L327)). 저장소 전체에서 코드
기반 맵 로드 후 `MapData.map_id`를 대입하는 경로가 없다. 따라서 현재 초기 Map01의
논리 데이터는 화면상 Map01이어도 `map_id == 0`이다. 이 값은 F5 저장 시 그대로 기록된다.

### 4.2 `CurrentMapScript`: 현재 맵의 동작 객체

`CurrentMapScript`는 `Box<dyn MapScript>` 하나를 보관하는 리소스다
([`maps/mod.rs:35-43`](../../avej-game/src/maps/mod.rs#L35-L43)). Startup 전에는
`EmptyMapScript`, 초기 맵 로드 후에는 `Map01Script`가 들어간다.

`handle_map_triggers_exclusive`는 위치/입력/시간 트리거를 먼저 수집하고,
`World::resource_scope`에서 현재 스크립트의 `on_event` 또는 `on_talk`를 호출한다
([`maps/mod.rs:247-264`](../../avej-game/src/maps/mod.rs#L247-L264)). Exclusive system을
사용하는 이유는 스크립트 콜백이 `&mut World`를 직접 받아 여러 리소스와 엔티티를
변경하기 때문이다.

```mermaid
flowchart LR
    Position["플레이어 TilePosition 변화"] --> Collector["handle_map_triggers_exclusive"]
    Keyboard["키보드 입력"] --> Collector
    UIQueue["UiActionQueue"] --> Collector
    Timer["TimeEvents.check()"] --> Collector
    Focus["FocusCache"] --> Collector
    Collector --> Events["EventType + event_id 목록"]
    Events --> Current["CurrentMapScript"]
    Current --> OnEvent["MapScript.on_event"]
    Current --> OnTalk["MapScript.on_talk"]
    OnEvent --> Logs["ConsoleLog / ActionLog"]
    OnEvent --> Flags["EventFlags / Inventory / MapData"]
```

### 4.3 플레이어 상태: 리소스가 아니라 컴포넌트 묶음

플레이어는 별도 `PlayerState` 리소스 하나가 아니라 하나의 엔티티에 여러 컴포넌트를
붙여 표현한다. 초기 스폰 구성은
[`map_renderer.rs:61-106`](../../avej-game/src/systems/map_renderer.rs#L61-L106)에 있다.

| 컴포넌트 | 의미 | 현재 저장 여부 |
|---|---|---|
| `Player` | 이름, 이동 누산기 | 이름은 실제 값 대신 `"Player"`로 하드코딩 저장; 누산기는 미저장 |
| `Transform` | 렌더링/충돌에 쓰는 월드 좌표 | 직접 미저장 |
| `TilePosition` | 논리 타일 좌표 | 저장됨 |
| `Direction` | 마지막 바라보는 방향 | 저장됨 |
| `InputDirection` | 최근 원시 입력 방향 | 미저장 |
| `PlayerAbility` | 힘/지능/민첩/매력/운 | 미저장 |
| `PlayerParameter` | HP/MP/골드 | 실제 값은 읽지 않고 저장 시스템이 고정값을 기록 |
| `Inventory` | `Vec<Item>` | 아이템 ID와 `aux1`, `aux2` 저장됨 |

`Transform`과 `TilePosition`은 함께 유지된다. 이동 시스템은 `Transform`을 픽셀 단위로
변경한 뒤 타일 좌표를 다시 계산해 `TilePosition`이 달라졌을 때만 갱신한다
([`player_movement.rs:77-126`](../../avej-game/src/systems/player_movement.rs#L77-L126)).

## 5. 리소스 등록 및 사용 현황

### 상태 표기

- **사용 중**: 현재 앱에 존재하며 등록된 시스템이 읽거나 쓴다.
- **등록만 됨**: 앱에 삽입되지만 현재 등록 시스템에서 의미 있게 소비되지 않는다.
- **동적**: Startup 또는 특정 입력 뒤 `Commands`/exclusive system이 삽입한다.
- **미연결**: 타입은 있지만 현재 앱 구성에는 들어오지 않는다.

| 리소스 | 생성 시점 | 주요 생산자/소비자 | 상태 |
|---|---|---|---|
| `ScreenColorMask` | `GamePlugin::build` | 타일/플레이어/NPC 렌더, UI 로그, 포커스 하이라이트 | 사용 중 |
| `EventFlags` | `GamePlugin::build` | Map01 대화/이벤트, F5 저장, F6 복원 | 사용 중 |
| `ActiveEvents` | `GamePlugin::build` | 현재 등록 시스템의 읽기/쓰기 없음 | 등록만 됨 |
| `TimeEvents` | `GamePlugin::build` | 맵 스크립트가 등록, trigger system이 update/check | 사용 중 |
| `ItemRegistry` | `GamePlugin::build`, Startup에서 채움 | 인벤토리 UI | 사용 중 |
| `Time<Fixed>` | `GamePlugin::build` | Bevy FixedUpdate 주기 60 Hz 설정 | 사용 중 |
| `MapTransition` | `GamePlugin::build` | Map01/F6이 요청 생산, 등록된 소비자는 없음 | 요청이 쌓일 수 있는 미완성 연결 |
| `FocusCache` | `GamePlugin::build` | focus detection이 기록, trigger system이 읽음 | 사용 중 |
| `CurrentMapScript` | build에서 빈 스크립트, Startup에서 Map01로 교체 | trigger system | 사용 중 |
| `InventoryActionQueue` | `GamePlugin::build` | 맵 이벤트가 push, `inventory_system`이 drain | 사용 중 |
| `UiActionQueue` | `GamePlugin::build` | UI 버튼이 push, trigger system이 drain | 사용 중 |
| `ConsoleLog` | `GamePlugin::build` | 맵 이벤트/시스템이 기록, UI가 읽음 | 사용 중 |
| `ActionLog` | `GamePlugin::build` | 자동 이벤트/도움말 기록, UI가 읽음 | 사용 중 |
| `MapData` | `setup_initial_map_exclusive` | 이동·충돌·렌더·포커스·이벤트·저장 | 동적, 사용 중 |
| `TileSheet` | `load_tile_sheet`의 `Commands` | 타일/플레이어/NPC 렌더 | 동적, 사용 중 |
| `LastTriggerTile` | trigger system의 첫 접근 시 | 같은 On 이벤트의 위치 정지 중 반복 방지 | 지연 생성, 사용 중 |
| `MapRenderState` | `setup_map_system` | 삽입 뒤 읽는 코드 없음 | 동적, 등록만 됨 |
| `LoadedGameData` | F6 로드 성공 시 | `restore_loaded_data_system`이 1회 적용 후 제거 | 일회성 동적 리소스 |
| `DialogueState` | 생성 경로 없음 | 없음 | 미연결 |
| `SaveData` | F5 함수 지역 값 | JSON 직렬화/역직렬화 | ECS 상시 리소스가 아닌 파일 스키마 |

리소스 생성 시점을 묶으면 다음과 같다.

```mermaid
flowchart TB
    subgraph Build["Plugin build 시 항상 삽입"]
        B1["ScreenColorMask"]
        B2["EventFlags / ActiveEvents / TimeEvents"]
        B3["ItemRegistry / MapTransition / FocusCache"]
        B4["CurrentMapScript - initially empty"]
        B5["InventoryActionQueue / UiActionQueue"]
        B6["ConsoleLog / ActionLog / Time Fixed"]
    end

    subgraph Startup["Startup에서 생성 또는 교체"]
        S1["TileSheet"]
        S2["MapData"]
        S3["CurrentMapScript - Map01"]
        S4["MapRenderState"]
    end

    subgraph Lazy["런타임 조건부"]
        L1["LastTriggerTile - first trigger pass"]
        L2["LoadedGameData - successful F6 load"]
    end

    subgraph Disconnected["현재 월드에 들어오지 않음"]
        D1["DialogueState"]
        D2["GameState machine"]
        D3["SaveData as persistent ECS resource"]
    end
```

## 6. `GameState`의 현재 사용 여부

`GameState` 자체는 올바른 `States` derive와 기본 variant를 갖는다
([`game_state.rs:3-11`](../../avej-game/src/core/game_state.rs#L3-L11)). 그러나 선언만으로
Bevy 상태 머신이 활성화되지는 않는다.

현재 코드에는 다음 연결이 없다.

- `App::init_state::<GameState>()` 또는 초기 상태 삽입
- `Res<State<GameState>>` 또는 `ResMut<NextState<GameState>>`
- `OnEnter(GameState::...)`, `OnExit(GameState::...)`
- `run_if(in_state(GameState::...))`

따라서 `#[default] MainMenu`도 실제 시작 화면을 의미하지 않는다. 앱은 Startup에서 즉시
Map01과 플레이어를 만들고 게임 시스템을 실행한다.

```mermaid
flowchart LR
    Enum["GameState enum"] --> Variants["MainMenu / InGame / Dialogue / Inventory / Paused"]
    Enum -.->|"init_state 등록 없음"| StateResource["State GameState"]
    StateResource -.->|"생성되지 않음"| NextState["NextState GameState"]
    StateResource -.->|"조건 없음"| StateSystems["OnEnter / OnExit / in_state"]

    App["현재 App"] --> Startup["즉시 Map01 및 플레이어 생성"]
    Startup --> AlwaysOn["등록된 gameplay 시스템 상시 실행"]
```

인벤토리가 좋은 예다. `GameState::Inventory`를 사용하지 않고, `I` 키 입력 시
`InventoryUiRoot` 엔티티의 존재 여부로 열림/닫힘을 판단한다
([`ui/inventory.rs:9-28`](../../avej-game/src/ui/inventory.rs#L9-L28)). 대화도
`DialogueState` 대신 현재 포커스에서 고정 질문 `"hello"`를 만들어
`CurrentMapScript::on_talk`로 직접 전달한다
([`maps/mod.rs:178-191`](../../avej-game/src/maps/mod.rs#L178-L191),
[`maps/mod.rs:256-260`](../../avej-game/src/maps/mod.rs#L256-L260)).

## 7. 상태 변경의 실제 데이터 흐름

### 7.1 액션 큐

UI 버튼은 `UiActionQueue.actions`에 값을 넣고, 다음 trigger 처리에서 `drain(..)`한다.
맵 이벤트가 아이템을 지급하거나 제거할 때는 `InventoryActionQueue.queue`에 넣고,
`inventory_system`이 플레이어의 `Inventory`에 적용한다.

```mermaid
sequenceDiagram
    participant UI as input_ui_system
    participant UQ as UiActionQueue
    participant Trigger as handle_map_triggers_exclusive
    participant Script as CurrentMapScript
    participant IQ as InventoryActionQueue
    participant Inventory as inventory_system
    participant Player as Player Inventory

    UI->>UQ: ButtonAction push
    Trigger->>UQ: actions.drain
    Trigger->>Script: on_event
    Script->>IQ: InventoryAction push
    Inventory->>IQ: queue.drain
    Inventory->>Player: 아이템 추가/제거/사용
```

같은 `Update` 스케줄 안에서 `inventory_system`과 맵 trigger 시스템은 서로 다른 스케줄에
있다(`Update`와 `PreUpdate`). 이 구조에서는 PreUpdate에서 쌓은 인벤토리 요청을 그 프레임의
Update에서 소비할 수 있다. 반대로 focus detection은 `Update`, trigger dispatch는
`PreUpdate`이므로 trigger 쪽은 이미 저장되어 있던 `FocusCache`를 읽는다.

### 7.2 시간 이벤트

`TimeEvents`는 실시간 초를 0.05초 단위의 논리 틱으로 바꾼다. 맵 스크립트는 현재 틱에
상대 오프셋을 더해 이벤트를 등록하고, trigger system은 만료 ID를 `EventType::Time`으로
현재 맵 스크립트에 전달한다
([`time_events.rs:45-105`](../../avej-game/src/resources/time_events.rs#L45-L105),
[`maps/mod.rs:231-254`](../../avej-game/src/maps/mod.rs#L231-L254)).

```mermaid
flowchart LR
    Delta["Time.delta_secs"] --> Acc["TimeEvents.accumulator"]
    Acc -->|"매 0.05초"| Tick["current_tick 증가"]
    Register["MapScript register offset, id"] --> Queue["절대 tick 기준 정렬 목록"]
    Tick --> Check["check()"]
    Queue --> Check
    Check --> Due["만료 event_id 목록"]
    Due --> Dispatch["on_event EventType::Time"]
```

시간 틱과 예약 목록은 현재 `SaveData`에 포함되지 않으며, 맵 전환 때 초기화하는 등록된
경로도 없다.

## 8. 현재 구조에서 특히 주의할 경계

### 8.1 “타입이 있다”와 “런타임에 있다”는 다르다

`#[derive(Resource)]`나 `#[derive(States)]`는 타입에 Bevy용 성질을 부여할 뿐, 앱에 자동
삽입하지 않는다. 이 차이 때문에 다음을 혼동하면 안 된다.

- `DialogueState`: 타입과 메서드는 있지만 월드에 삽입되지 않는다.
- `SaveData`: `Resource` derive가 있지만 현재는 지역 직렬화 값이다.
- `GameState`: `States` derive가 있지만 앱 상태 머신은 없다.
- `MapTransition`: 월드에는 있지만 소비 시스템이 스케줄에 없다.

### 8.2 코드 맵과 JSON 맵은 서로 다른 로딩 계통이다

초기 게임은 `Map01Script::on_load`가 Rust 상수에서 `MapData`를 채우는 코드 기반 계통이다.
반면 미등록 `map_transition_system`은 `map_loader::load_map`을 통해
`assets/maps/mapNN.json`을 읽도록 작성되어 있다. 이 둘은 현재 하나의 맵 팩토리나
수명주기로 통합되어 있지 않다. 자세한 영향은
[저장·로드와 맵 전환](./11-save-load-and-map-transition.md)에서 다룬다.

### 8.3 전환 시 함께 리셋되어야 할 상태가 명시되지 않았다

`LastTriggerTile`, `FocusCache`, `TimeEvents`, `CurrentMapScript`는 모두 현재 맵 문맥과
연관된다. 그러나 정의된 `map_transition_system`은 `MapData`, `MapEntity`, 플레이어 위치만
다루며 이 리소스들의 교체·초기화 코드는 없다. 더구나 그 시스템 자체가 미등록이다.
따라서 이 항목들은 “현재 구현된 전환 계약”이 아니라 향후 전환 수명주기를 정할 때
명시해야 할 상태 목록이다.

## 9. 코드 읽기 체크리스트

상태 관련 동작을 추적할 때는 다음 순서로 확인하는 것이 안전하다.

1. 타입에 `Resource`/`States` derive가 있는지보다 먼저 `GamePlugin::build`에서 실제 삽입·등록되는지 본다.
2. Startup의 `.chain()` 여부와 각 시스템이 `Commands`로 지연 삽입하는지, exclusive `World`로 즉시 삽입하는지 구분한다.
3. `MapData`와 플레이어 컴포넌트 중 어느 쪽이 해당 값의 원본인지 확인한다.
4. 큐 리소스는 producer뿐 아니라 실제 `drain`하는 consumer가 등록됐는지 확인한다.
5. 저장 필드가 존재하는지뿐 아니라 F5에서 실제 값을 채우고 F6에서 실제 적용하는지도 확인한다.

## 10. 관련 문서

- [저장·로드와 맵 전환](./11-save-load-and-map-transition.md)
- [기존 Rust/Bevy 프로젝트 구조 문서](../02-rust-bevy-project-structure.md)
