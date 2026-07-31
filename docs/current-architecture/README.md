# AVEJ 현재 아키텍처 문서

이 디렉토리는 2026-07-31 기준 `avej-game` 소스의 **현재 구현 구조**를 설명한다. 초기 설계안이나 원작 분석을 다시 정리한 문서가 아니라, 지금 저장소에서 실제로 컴파일되는 코드와 `GamePlugin`에 등록된 실행 경로를 기준으로 작성한 스냅샷이다.

## 문서가 답하려는 질문

- 프로그램은 어디에서 시작하며 어떤 시스템이 어떤 스케줄에서 실행되는가?
- 디렉토리와 Rust 파일은 각각 어떤 역할을 맡는가?
- Bevy ECS의 Entity, Component, Resource, System이 어떻게 연결되는가?
- 플레이어의 이동, 충돌, 포커스, 액션은 어떤 데이터 흐름을 갖는가?
- Map, Event, Search, Look, Talk는 어떻게 표현되고 실행되는가?
- 타일, NPC, 플레이어, 시야와 그림자는 어떤 순서로 렌더링되는가?
- 저장/로드와 맵 전환은 어디까지 구현되어 있고 무엇이 아직 연결되지 않았는가?

## 상태 표기

문서에서는 구현 상태를 다음 세 단계로 구분한다.

| 표기 | 의미 |
|---|---|
| **실행 경로** | `GamePlugin` 또는 다른 실행 중 시스템에서 실제로 등록·호출됨 |
| **구현됨, 미연결** | 타입이나 함수는 존재하지만 현재 앱 스케줄에서 호출되지 않음 |
| **골격/예정** | 파일 또는 타입만 존재하거나 주요 동작이 아직 비어 있음 |

이 구분이 중요한 이유는 이 프로젝트에 완성된 함수, 실험용 코드, 이전 방식의 잔재가 함께 있기 때문이다. 파일이 존재한다는 사실만으로 현재 게임에서 실행된다고 판단하면 안 된다.

## 전체 구조 한눈에 보기

```mermaid
flowchart LR
    Entry["main.rs\n애플리케이션 진입"] --> Bevy["Bevy DefaultPlugins"]
    Entry --> GamePlugin["core::GamePlugin"]

    GamePlugin --> Startup["Startup\n자산·UI·Map01·초기 렌더"]
    GamePlugin --> PreUpdate["PreUpdate\n맵 트리거 처리"]
    GamePlugin --> FixedUpdate["FixedUpdate\n플레이어 입력·이동"]
    GamePlugin --> Update["Update\n게임플레이·렌더 보조·UI"]
    GamePlugin --> PostUpdate["PostUpdate\n카메라 뷰포트"]

    Startup --> World["Bevy World"]
    PreUpdate --> World
    FixedUpdate --> World
    Update --> World
    PostUpdate --> World

    World --> Components["Components\nPlayer, Npc, TilePosition, Focus..."]
    World --> Resources["Resources\nMapData, EventFlags, Logs, Queues..."]
    World --> Entities["Entities\nTiles, Player, NPC, UI, Shadow..."]
```

```mermaid
flowchart TD
    MapScript["CurrentMapScript\n현재 맵별 규칙"] --> MapData["MapData\n타일·이벤트·NPC 데이터"]
    MapData --> Renderer["Map Renderer"]
    MapData --> Collision["Collision"]
    MapData --> Focus["Focus Detection"]
    MapData --> Trigger["Map Trigger Dispatcher"]
    MapData --> ProcessMap["15×15 Tile ProcessMap"]
    MapData --> NpcLos["NPC Bresenham 3-ray"]
    MapData --> Shadow["Visible-caster Shadow"]

    Player["Player Entity"] --> Collision
    Player --> Focus
    Player --> Trigger
    Player --> ProcessMap
    Player --> NpcLos
    Player --> Shadow

    ProcessMap --> TileVisibility["Map tile Visibility"]
    TileVisibility --> Shadow
    NpcLos --> NpcDisplay["NPC Visibility / Tier Brightness"]

    Focus --> FocusCache["FocusCache"]
    FocusCache --> Trigger
    Trigger --> MapScript
    MapScript --> Logs["ConsoleLog / ActionLog"]
    MapScript --> InventoryQueue["InventoryActionQueue"]
    MapScript --> EventFlags["EventFlags"]
```

## 문서 목록

| 번호 | 문서 | 핵심 내용 |
|---:|---|---|
| 01 | [디렉토리 구조와 파일 역할](01-directory-structure.md) | 저장소 트리, 모듈 경계, 중요 파일 |
| 02 | [부트스트랩과 시스템 스케줄](02-bootstrap-and-scheduling.md) | `main`, `GamePlugin`, Startup/Update 실행 구조 |
| 03 | [코어 상태와 리소스](03-core-state-and-resources.md) | 전역 상태, ECS 리소스, `GameState` 현황 |
| 04 | [ECS 데이터 모델](04-ecs-data-model.md) | Entity/Component/Resource 관계와 수명 |
| 05 | [렌더링 파이프라인](05-rendering-pipeline.md) | 타일·플레이어·NPC·레이어 렌더링 |
| 06 | [카메라·시야·그림자](06-camera-visibility-shadow.md) | 뷰포트, 15×15 타일 `ProcessMap`, NPC 3-ray LOS, 재사용 그림자 메시 |
| 07 | [플레이어 액션과 포커스](07-player-actions-and-focus.md) | 이동, 충돌, 방향, FocusCache, 액션 |
| 08 | [맵 이벤트와 Search/Look](08-map-events-search-look.md) | MapData, EventType, 탐색 및 조사 흐름 |
| 09 | [맵 스크립트·대화·NPC](09-map-scripts-dialogue-npc.md) | `MapScript`, `on_event`, `on_talk`, NPC |
| 10 | [UI·콘솔·인벤토리](10-ui-console-inventory.md) | 4영역 레이아웃, 로그, 버튼, 아이템 UI |
| 11 | [저장/로드와 맵 전환](11-save-load-and-map-transition.md) | SaveData, F5/F6, 전환 예약과 미연결 지점 |
| 12 | [자산과 맵 변환](12-assets-and-map-conversion.md) | BMP 내장 로딩, JSON/Pascal 변환 도구 |
| 13 | [시스템 의존성과 데이터 흐름](13-system-dependency-map.md) | 시스템별 읽기/쓰기, 순서 민감 구간 |
| 14 | [현재 상태와 확장 가이드](14-current-status-and-extension-guide.md) | 동작/미연결/골격 분류, 안전한 확장 순서 |
| 15 | [용어집](15-glossary.md) | Bevy 및 AVEJ 프로젝트 용어 |

## 권장 읽기 순서

```mermaid
flowchart LR
    A["01 구조"] --> B["02 부트스트랩"]
    B --> C["03 상태·리소스"]
    C --> D["04 ECS 모델"]
    D --> E{"관심 영역"}
    E -->|그래픽| F["05 → 06 → 12"]
    E -->|게임플레이| G["07 → 08 → 09"]
    E -->|UI·데이터| H["10 → 11"]
    F --> I["13 의존성"]
    G --> I
    H --> I
    I --> J["14 확장 가이드"]
```

처음 프로젝트를 보는 개발자는 01~04를 먼저 읽는 것이 좋다. 특정 기능을 수정하려면 해당 영역 문서와 13번 의존성 문서를 함께 본다.

## 현재 구현의 핵심 특징

1. **단일 `GamePlugin` 중심 구성**
   대부분의 리소스 초기화와 시스템 등록이 `src/core/mod.rs`에 집중되어 있다.

2. **맵별 Rust 스크립트**
   현재 초기 맵은 `Map01Script`가 `MapData`를 채우고 `MapScript` 트레이트가 이벤트와 NPC 대화를 처리한다.

3. **데이터와 표현의 분리**
   `MapData`는 타일 ID, 이벤트, NPC 배치를 보유하고, 렌더러는 이를 Sprite Entity로 변환한다.

4. **포커스 기반 상호작용**
   플레이어 앞쪽 타일을 스캔해 `FocusCache`에 Look/Search/Talk/Action/Open 중 하나를 저장하고, 키보드나 UI 액션이 이를 실행한다.

5. **원작의 저해상도 BMP 자산 직접 사용**
   BMP를 빌드에 포함하고 자체 디코더로 RGBA `Image`를 만든 뒤 Sprite의 `rect`로 타일과 캐릭터 영역을 선택한다.

6. **실행 경로와 실험 코드의 공존**
   맵 전환, 별도 대화 상태, JSON 맵 로더 등은 구현 일부가 존재하지만 현재 주 실행 경로와 완전히 결합되어 있지 않다.

## 현재 프레임의 대표 데이터 흐름

```mermaid
sequenceDiagram
    participant Input as Keyboard/UI
    participant Move as player_input_system
    participant World as Player Components
    participant Focus as focus_detection_system
    participant Trigger as handle_map_triggers_exclusive
    participant Script as CurrentMapScript
    participant UI as Console/Action Log

    Input->>Move: 방향 입력
    Move->>World: Transform, TilePosition, Direction 갱신
    World->>Focus: 현재 위치와 방향 제공
    Focus->>World: FocusCache 갱신
    Input->>Trigger: A/R/S/W 또는 버튼 액션
    Trigger->>World: FocusCache와 MapData 조회
    Trigger->>Script: on_event 또는 on_talk
    Script->>UI: 메시지 추가
```

> 주의: 위 다이어그램은 개념 흐름이다. 실제 Bevy 스케줄에서 `PreUpdate`, `FixedUpdate`, `Update`가 분리되어 있으므로 같은 화면 프레임에서 관찰되는 시점은 [02 부트스트랩과 시스템 스케줄](02-bootstrap-and-scheduling.md)을 기준으로 판단해야 한다.

## 문서 유지 규칙

- `GamePlugin`의 시스템 등록이 바뀌면 02번과 13번 문서를 함께 갱신한다.
- Component 또는 Resource가 추가되면 03번과 04번의 표를 갱신한다.
- `MapScript` 인터페이스나 `EventType`이 바뀌면 08번과 09번을 함께 갱신한다.
- 렌더링 Z 값, 타일 범위 또는 시야 판정이 바뀌면 05번과 06번을 함께 갱신한다.
- 아직 연결되지 않은 코드를 연결할 때는 상태 표기를 **구현됨, 미연결**에서 **실행 경로**로 변경한다.
- 미래 설계를 현재 동작처럼 서술하지 않는다. 계획은 14번 문서의 제안 구역에 따로 기록한다.

## 관련 기존 문서

- 상위 개발 계획: [../01-development-plan.md](../01-development-plan.md)
- 초기 Rust/Bevy 구조안: [../02-rust-bevy-project-structure.md](../02-rust-bevy-project-structure.md)
- 원작 및 플랫폼 분석: [../../reference/README.md](../../reference/README.md)
- 게임 빌드 방법: [../../BUILD.md](../../BUILD.md)
