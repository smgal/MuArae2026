# MapScript, 대화, NPC 구조

> 기준: 2026-07-31의 현재 코드. “대화용 구조가 존재한다”와 “플레이 중 그 구조에 도달할 수 있다”를 구분해 기록한다.

## 1. 개요

맵별 게임 로직은 `MapScript` 트레이트 구현체로 묶여 있다. 활성 스크립트는 `CurrentMapScript(Box<dyn MapScript>)` 리소스 한 개에 저장되고, exclusive system이 이벤트와 NPC 대화를 이 객체에 위임한다.

```mermaid
flowchart LR
    MAPDATA["MapData<br/>타일·이벤트·NPC 정의"] --> TRIGGER["handle_map_triggers_exclusive"]
    INPUT["On / Time / Focus 입력"] --> TRIGGER
    TRIGGER --> CURRENT["CurrentMapScript"]
    CURRENT --> EVENT["on_event"]
    CURRENT --> TALK["on_talk"]
    EVENT --> WORLD["World 리소스·컴포넌트 변경"]
    TALK --> WORLD
    TALK --> CONSOLE["ConsoleLog에 NPC 응답"]
```

현재 시작 시 활성화되는 구현체는 `Map01Script`뿐이다. `Map02Script`와 `Map03Script`는 코드에 존재하지만 이를 선택해 `CurrentMapScript`로 교체하는 팩토리와 등록된 전환 시스템이 없다.

## 2. 관련 파일과 역할

| 파일 | 주요 타입/함수 | 역할 | 현재 상태 |
|---|---|---|---|
| [`maps/mod.rs`](../../avej-game/src/maps/mod.rs) | `MapScript`, `CurrentMapScript`, `setup_initial_map_exclusive`, `handle_map_triggers_exclusive` | 맵 스크립트 인터페이스, 활성 객체, 시작/디스패치 | 사용 중 |
| [`maps/map01.rs`](../../avej-game/src/maps/map01.rs) | `Map01Script` | 아파트 복도 이벤트, 시간 독백, 도움맨 대화, 열쇠 진행 | 활성 |
| [`maps/map02.rs`](../../avej-game/src/maps/map02.rs) | `Map02Script` | 방 이벤트, TV/리모콘, 문 처리 | 구현됐지만 비활성 |
| [`maps/map03.rs`](../../avej-game/src/maps/map03.rs) | `Map03Script` | 사막 이벤트와 복귀 예정 액션 | 구현됐지만 비활성·일부 TODO |
| [`resources/map_data.rs`](../../avej-game/src/resources/map_data.rs) | `NPCSpawn` | 맵에 선언되는 NPC 원본 데이터 | 사용 중 |
| [`components/npc.rs`](../../avej-game/src/components/npc.rs) | `Npc`, `NpcId`, `NpcTilePosition`, `NpcSpriteAnimation`, `NpcLineOfSight` | 스폰된 NPC의 정체성, 애니메이션, LOS 결과 컴포넌트 | 사용 중, 일부 중복 필드 |
| [`systems/map_renderer.rs`](../../avej-game/src/systems/map_renderer.rs) | `spawn_npcs` | `NPCSpawn`을 실제 엔티티로 변환 | 시작 시 사용 |
| [`systems/visibility.rs`](../../avej-game/src/systems/visibility.rs) | `npc_line_of_sight_system` | 플레이어에서 NPC 중심·양측까지 Bresenham 3-ray 판정 | Update 체인에서 사용 |
| [`systems/npc_sprite.rs`](../../avej-game/src/systems/npc_sprite.rs) | `update_npc_sprite_system` | char type별 애니메이션과 ray 수별 밝기 | Update 체인에서 사용 |
| [`systems/focus_system.rs`](../../avej-game/src/systems/focus_system.rs) | NPC 우선 포커스 | 인접 NPC를 `FocusType::Talk`로 변환 | 사용 중 |
| [`resources/dialogue_state.rs`](../../avej-game/src/resources/dialogue_state.rs) | `DialogueState` | 열린 NPC와 입력 문자열을 보관하는 최소 모델 | 리소스 미삽입·미사용 |
| [`resources/talk_data.rs`](../../avej-game/src/resources/talk_data.rs) | `get_talk_response` | 별도의 함수형 Map01 대사 데이터 | 컴파일되지만 호출 없음 |
| [`ui/dialogue.rs`](../../avej-game/src/ui/dialogue.rs) | `dialogue_ui_plugin` | 빈 대화 UI 플러그인 자리 | `ui/mod.rs`에도 미등록 |
| [`core/game_state.rs`](../../avej-game/src/core/game_state.rs) | `GameState::Dialogue` | 대화 상태 열거값 | App에 States로 미등록 |
| [`resources/event_state.rs`](../../avej-game/src/resources/event_state.rs) | `EventFlags` | 대화 진행 조건/기억 | Map01 대화에서 일부 사용 |
| [`systems/inventory.rs`](../../avej-game/src/systems/inventory.rs) | `InventoryActionQueue` | 대화/이벤트의 아이템 변경 경로 | 이벤트는 큐, 일부 대화는 직접 변경 |

## 3. `MapScript` 인터페이스

```mermaid
classDiagram
    class MapScript {
        <<trait>>
        on_load(World)
        on_unload(World)
        on_event(World, EventType, event_id)
        on_talk(World, npc_id, question)
    }
    class CurrentMapScript {
        Box script
    }
    class EmptyMapScript
    class Map01Script
    class Map02Script
    class Map03Script

    MapScript <|.. EmptyMapScript
    MapScript <|.. Map01Script
    MapScript <|.. Map02Script
    MapScript <|.. Map03Script
    CurrentMapScript *-- MapScript
```

| 메서드 | 호출 의도 | 현재 호출 상태 |
|---|---|---|
| `on_load(&mut self, &mut World)` | 맵 데이터 구성, 초기 로그/BGM/시간 이벤트 등록 | 시작 시 Map01에만 호출 |
| `on_unload(&mut self, &mut World)` | 맵별 정리 | 기본 빈 구현이며 호출 지점 없음 |
| `on_event(&mut self, &mut World, EventType, i32)` | On/Open/Read/Search/Action/Time 처리 | 활성 Map01에 사용 |
| `on_talk(&mut self, &mut World, i32, &str)` | NPC ID와 질문 키워드에 대한 응답 | 인접 NPC 액션 시 사용, 질문은 현재 항상 `hello` |

트레이트는 `Send + Sync`를 요구하므로 Bevy 리소스로 안전하게 저장할 수 있다. 메서드가 `&mut World`를 직접 받으므로 스크립트는 쿼리, 리소스, 타일, 로그, 인벤토리를 한 곳에서 자유롭게 바꿀 수 있다. 반면 의존성이 함수 시그니처에 드러나지 않고 런타임 리소스 존재 여부에 의존한다.

## 4. 시작 시 스크립트 수명주기

`GamePlugin`의 Startup 체인은 로더와 UI를 준비한 뒤 Map01을 로드하고 마지막에 렌더링한다.

```mermaid
sequenceDiagram
    participant App as GamePlugin Startup
    participant Setup as setup_initial_map_exclusive
    participant Script as Map01Script
    participant Data as MapData
    participant Renderer as setup_map_system

    App->>App: TileSheet와 ItemRegistry 로드
    App->>App: UI 레이아웃 생성
    App->>Setup: exclusive startup 호출
    Setup->>Data: MapData::default 삽입
    Setup->>Script: 인스턴스 생성
    Setup->>Script: on_load(World)
    Script->>Data: 타일·이벤트·NPC 채우기
    Setup->>Setup: CurrentMapScript(Map01Script) 삽입
    App->>Renderer: MapData로 타일/플레이어/NPC 스폰
```

`CurrentMapScript::default`는 `EmptyMapScript`를 담지만, Startup에서 다시 Map01로 교체된다. 빈 스크립트는 초기화 순서상 안전장치일 뿐 정상 시작 경로의 활성 로직은 아니다.

## 5. 런타임 이벤트 위임

`handle_map_triggers_exclusive`는 일반 Bevy 시스템 매개변수 대신 `&mut World`를 받는다. 활성 스크립트 리소스와 World를 동시에 가변 접근하기 위해 `resource_scope`를 사용한다.

```mermaid
sequenceDiagram
    participant Trigger as handle_map_triggers_exclusive
    participant World as Bevy World
    participant Current as CurrentMapScript
    participant Script as dyn MapScript

    Trigger->>Trigger: On/Input/Time 트리거 수집
    Trigger->>World: resource_scope 시작
    World->>Current: Mut 리소스 대여
    loop 수집된 이벤트
        Trigger->>Script: on_event(World, type, id)
        Script->>World: 로그/타일/플래그/인벤토리 변경
    end
    opt Talk 트리거
        Trigger->>Script: on_talk(World, npc_id, "hello")
        Script-->>Trigger: Option<String>
    end
```

이벤트 여러 개와 Talk가 같은 프레임에 있으면 모든 `on_event`를 먼저 실행한 뒤 `on_talk`를 호출한다.

트레이트 주석에는 `on_talk`가 `None`을 반환하면 기본 대화를 사용한다고 적혀 있지만 실제 디스패처에 기본 처리 분기는 없다. `None`이면 아무 메시지도 표시하지 않는다.

## 6. 맵 스크립트별 현재 구현

### 6.1 비교표

| 항목 | Map01 | Map02 | Map03 |
|---|---|---|---|
| 활성화 | 시작 시 활성 | 선택 경로 없음 | 선택 경로 없음 |
| 맵 크기 | 유니코드 코드 데이터, 약 63×25 | 코드 데이터 10×10 | 코드 데이터 약 31×9 |
| 공통 로더 | 사용 | 자체 파서 | 자체 파서 |
| `map_id` 설정 | 안 함 | 안 함 | 안 함 |
| On | 독백/튜토리얼/전환 예약 | 방 독백 | 분기 본문 없음 |
| Read | 401~405호 문 설명 | 없음 | 없음 |
| Search | 캐비넷 열쇠 | 리모콘/포스터/모니터 | 없음 |
| Action | 없음 | TV 로직, ID 2 미처리 | 복귀 예정, ID 2 미처리 |
| Open | 복도 문/404호/계단 | 주방 문 토글 | 없음 |
| Time | 도입 독백 1~3 | 도입 이벤트 등록, 처리 분기 없음 | 도입 대사 |
| Talk | 도움맨 1/2 | 항상 `None` | 항상 `None` |
| `on_unload` | 기본 빈 구현 | 기본 빈 구현 | 기본 빈 구현 |

### 6.2 Map01의 책임

```mermaid
flowchart TD
    M1["Map01Script"] --> LOAD["맵 데이터와 NPC 로드"]
    M1 --> STORY["On/Time 독백"]
    M1 --> DOORS["문 읽기와 열기"]
    M1 --> KEY["캐비넷 열쇠 획득"]
    M1 --> HELP1["도움맨1 키워드 대화"]
    M1 --> HELP2["도움맨2 열쇠 퀘스트"]
    M1 --> TRANSITION["Map02 전환 예약"]
```

Map01은 현재 게임의 실제 플레이 가능한 서사 대부분을 한 파일에 포함한다. 이벤트 결과는 `ActionLog`와 `ConsoleLog`에 출력하고, 대화 조건은 `EventFlags`와 플레이어 `Inventory`를 직접 조회한다.

### 6.3 Map02의 책임과 빈틈

- Search ID 1은 아이템 ID 2를 추가한다.
- Action ID 1은 아이템 ID 2 소지 여부에 따라 TV 메시지를 바꾼다.
- Open ID 1은 `(7, 8)` 타일을 XOR 1로 토글한다.
- On ID 1은 방 독백을 출력한다.
- on_load에서 Time ID 1을 예약하지만 `on_event`에 `EventType::Time` 분기가 없다.
- Action ID 2가 데이터에는 있으나 처리 분기가 없다.
- NPC 한 명이 데이터에 있으나 `on_talk`는 항상 `None`이다.

### 6.4 Map03의 책임과 빈틈

- on_load에서 사막 독백과 Time ID 1을 예약한다.
- Time ID 1은 “여기는...?” 대사를 출력한다.
- Action ID 1은 Map02로 돌아갈 예정이라는 메시지만 출력하고 실제 전환은 TODO다.
- Action ID 2가 데이터에는 있으나 처리하지 않는다.
- On ID 1/2가 데이터에 있으나 `EventType::On` 분기 본문은 비어 있다.
- NPC 한 명이 데이터에 있으나 `on_talk`는 항상 `None`이다.

## 7. NPC 생성 구조

### 7.1 데이터에서 엔티티까지

```mermaid
flowchart LR
    RAW["MAP_NPCS<br/>(x, y, char_type, name)"] --> SPAWNDATA["NPCSpawn"]
    SPAWNDATA --> SPAWN["spawn_npcs"]
    SPAWN --> ENTITY["NPC Entity"]
    ENTITY --> NPC["Npc<br/>name, char_type"]
    ENTITY --> ID["NpcId<br/>배열 인덱스"]
    ENTITY --> POS["TilePosition"]
    ENTITY --> NPOS["NpcTilePosition"]
    ENTITY --> ANI["NpcSpriteAnimation"]
    ENTITY --> LOS["NpcLineOfSight<br/>rays_reached 0..3"]
    ENTITY --> SPRITE["Sprite + Transform<br/>z 0.5"]
    ENTITY --> MAPENTITY["MapEntity"]
```

`spawn_npcs`는 위치가 맵 범위를 벗어나면 해당 NPC를 건너뛴다. 유효한 NPC는 다음 컴포넌트를 받는다.

| 컴포넌트 | 용도 |
|---|---|
| `Npc` | 이름과 `char_type` 보관 |
| `NpcId(idx as u32)` | `MAP_NPCS` 배열의 0-based 인덱스, 대화 분기 키 |
| `TilePosition` | 포커스와 플레이어 이동 충돌이 조회 |
| `NpcTilePosition` | NPC 전용 위치 모델이지만 현재 다른 시스템이 조회하지 않음 |
| `NpcSpriteAnimation` | NPC마다 다른 애니메이션 위상 |
| `NpcLineOfSight` | 세 Bresenham ray 중 도달한 개수 0~3; `Npc`의 required component이자 표시 밝기 입력 |
| `Sprite`, `Transform` | 월드 렌더링과 NPC LOS 좌표; NPC Z는 0.5 |
| `MapEntity` | 맵 전환 시 제거 대상 표시 |

### 7.2 NPC가 연결되는 시스템

```mermaid
flowchart TD
    NPCENTITY["NPC Entity"] --> FOCUS["focus_detection_system<br/>Talk 포커스"]
    NPCENTITY --> COLLISION["player_input_system<br/>NPC 타일 충돌"]
    NPCENTITY --> LOS["npc_line_of_sight_system<br/>Transform 기반 3-ray"]
    PLAYER["Player Transform"] --> LOS
    MAP["MapData 투과성"] --> LOS
    LOS --> RESULT["NpcLineOfSight + Visibility"]
    RESULT --> ANIM["update_npc_sprite_system<br/>애니메이션 + 단계 밝기"]
    NPCENTITY --> CLEANUP["MapEntity 기반 전환 정리<br/>처리 시스템은 현재 미등록"]
```

NPC는 타일용 15×15 `ProcessMap` 쿼리에서 `Without<Npc>`로 제외된다. NPC 가시성은 별도의 실제 선분 검사이며, 0 ray이면 `Hidden`, 하나 이상이면 `Inherited`다. NPC는 현재 정지 상태다. 이동/AI/Direction 컴포넌트가 없고 이름표를 렌더링하는 시스템도 없다. `Npc.name`은 데이터로 보존되지만 실제 Talk 디스패치는 이름이 아니라 `NpcId`를 사용한다.

### 7.3 스프라이트 선택

`char_type` 0..7은 `FACE_TABLE`을 거쳐 아틀라스 face 인덱스로 바뀐다. 시간 틱과 NPC별 `phase`가 `ANIME_TABLE` 문자열의 A~D 패턴을 선택한다.

```mermaid
flowchart LR
    TYPE["Npc.char_type"] --> FACE["FACE_TABLE"]
    TYPE --> SEQ["ANIME_TABLE"]
    TIME["elapsed / 0.25초"] --> SEQ
    PHASE["NpcSpriteAnimation.phase"] --> SEQ
    LOS["NpcLineOfSight.rays_reached"] --> BRIGHT["8-bit RGB<br/>hidden, C*85/256, C*171/256, full"]
    SEQ --> PATTERN["addPattern 0..3"]
    FACE --> RECT["아틀라스 Rect 계산"]
    PATTERN --> RECT
    RECT --> SPRITE["Npc Sprite 갱신"]
    BRIGHT --> SPRITE
```

NPC는 바라보는 방향에 따른 프레임 전환 없이 캐릭터 타입과 시간 애니메이션만 사용한다. 색은 같은 Update 체인의 앞 단계에서 계산된 ray 수에 따라 0, 약 1/3, 약 2/3, 전체 밝기로 바뀐다. 0 ray인 NPC는 `Visibility::Hidden`도 함께 적용되며, NPC Z=0.5는 그림자 Z=0.1보다 위다.

## 8. NpcId와 Map01 대화 대상

Map01의 배열 순서가 그대로 `NpcId`다.

| 배열 인덱스 / `NpcId` | 위치 | 이름 | `char_type` | `Map01Script::on_talk` |
|---:|---:|---|---:|---|
| 0 | `(60, 13)` | 빈 문자열 | 0 | 분기 없음 → `None` |
| 1 | `(4, 20)` | 도움맨1 | 2 | 키워드 대화 구현 |
| 2 | `(6, 20)` | 도움맨2 | 3 | 열쇠 진행 대화 구현 |

이 0-based 규칙은 `resources/talk_data.rs`의 `personal_id` 규칙과도 맞는다. 다만 현재 실제 대화는 `talk_data.rs`가 아니라 `Map01Script::on_talk`를 호출한다.

## 9. 실제 대화 진입 경로

```mermaid
sequenceDiagram
    participant Player as Player
    participant Focus as focus_detection_system
    participant Cache as FocusCache
    participant User as 사용자
    participant Trigger as handle_map_triggers_exclusive
    participant Script as Map01Script
    participant Log as ConsoleLog

    Player->>Focus: NPC 인접 타일을 바라봄
    Focus->>Cache: Talk, npc_id 저장
    User->>Trigger: W / UI 대화 / A / Enter / Space
    Trigger->>Cache: Talk 포커스 확인
    Trigger->>Script: on_talk(npc_id, "hello")
    Script-->>Trigger: Some(response) 또는 None
    opt Some(response)
        Trigger->>Log: "NPC: response" 추가
    end
```

현재 질문 문자열은 사용자 입력이 아니라 하드코딩된 `"hello"`다. 따라서 `on_talk`에 다양한 키워드 분기가 있어도 일반 플레이에서 접근 가능한 것은 greeting 분기뿐이다.

| 키워드 분기 | 코드 존재 | 현재 UI/입력으로 도달 |
|---|---|---|
| `hello`, `hi`, `안녕` | 있음 | `hello`로 도달 |
| `bye`, `exit`, `작별` | 있음 | 도달 불가 |
| `이름`, `name` | 있음 | 도달 불가 |
| `도움맨`, `도움맨1`, `수수료` | 있음 | 도달 불가 |
| 임의 질문 | fallback 있음 | 도달 불가 |

대화 세션이라는 개념도 없다. 액션 한 번이 `on_talk` 한 번과 응답 한 번으로 끝나며, 플레이어 이동을 잠그거나 `GameState::Dialogue`로 전환하지 않는다.

## 10. 도움맨 대화 상태도

### 10.1 도움맨1

```mermaid
stateDiagram-v2
    [*] --> Greeting
    Greeting --> DoorOpenReply: tile(5,16) == 39
    Greeting --> IntroReply: 그 외
    IntroReply --> NameKnown: 질문이 이름/name
    NameKnown --> Flag1001: EventFlags 1001 = true
    Flag1001 --> KnownNameReply: 도움맨1 질문
    IntroReply --> UnknownNameReply: Flag1001 없이 도움맨1 질문
    IntroReply --> HelperReply: 도움맨 질문
    IntroReply --> FeeReply: 수수료 질문
    IntroReply --> UnknownReply: 기타 질문
```

현재 플레이 경로는 `hello`만 보내므로 `Greeting`의 문 상태 응답까지만 도달한다. 이름 질문에 의해 설정되는 1001 플래그는 대화 입력 UI가 연결되기 전까지 정상 플레이에서 설정되지 않는다.

### 10.2 도움맨2와 열쇠 진행

```mermaid
stateDiagram-v2
    [*] --> Greeting
    Greeting --> HasRoomKey: item 2 보유
    Greeting --> HasUnknownKey: item 1 보유
    Greeting --> NoKey: 둘 다 없음
    HasRoomKey --> UsageHelp
    HasUnknownKey --> SwapKeys
    SwapKeys --> RemoveItem1
    RemoveItem1 --> AddItem2
    NoKey --> FirstGuide: flag 2002 false
    NoKey --> Reminder: flag 2002 true
    FirstGuide --> SetFlag1002
    SetFlag1002 --> SetFlag2002
    Reminder --> SetFlag2002
    UsageHelp --> SetFlag2002
    AddItem2 --> SetFlag2002
```

도움맨2의 greeting 분기는 현재도 `hello`로 도달할 수 있으므로 열쇠 교환 진행은 작동한다. 여기서는 `InventoryActionQueue`를 거치지 않고 플레이어 `Inventory`를 직접 수정한다.

튜토리얼 응답은 `Z`로 아이템을 손에 든다고 설명하지만 장비/손 슬롯과 `Z` 입력은 구현되어 있지 않다. 실제 404호 문 로직은 아이템 ID 2의 소지 여부만 확인해 자동으로 연다.

## 11. 병존하는 두 대화 구현

저장소에는 같은 Map01 대사를 담은 두 계열이 있다.

```mermaid
flowchart TD
    ACTUAL["현재 실제 경로"] --> MS["Map01Script::on_talk"]
    MS --> WORLDSTATE["World의 EventFlags/Inventory/MapData 사용"]

    ALT["별도 함수형 경로"] --> TD["talk_data::get_talk_response"]
    TD --> STATIC["map_id/personal_id/question만 사용"]

    DSTATE["DialogueState"] -.->|연결 없음| ACTUAL
    DSTATE -.->|연결 없음| ALT
    DUI["ui/dialogue.rs 빈 플러그인"] -.->|연결 없음| DSTATE
```

### `MapScript::on_talk`

- 현재 디스패처가 직접 호출한다.
- `&mut World`를 통해 문 상태, 플래그, 아이템을 조회/변경한다.
- Map01의 실제 진행 로직을 포함한다.

### `talk_data::get_talk_response`

- `resources/mod.rs`에서 모듈은 컴파일되지만 함수 재노출은 주석 처리되어 있다.
- 호출 지점이 없다.
- 상태 변경 없이 문자열만 반환하는 옛/대안 구현이다.
- 대사 내용이 `Map01Script`와 완전히 같지 않아 두 곳을 동시에 유지하면 불일치 가능성이 있다.

### `DialogueState`와 대화 UI

- `DialogueState`는 `npc_entity`와 `input_text`를 보관하고 `open/close` 메서드를 제공한다.
- `GamePlugin`이 이 리소스를 삽입하지 않는다.
- `ui/dialogue.rs`는 빈 함수만 있고 `ui/mod.rs`에서 모듈로 선언하지도 않는다.
- 텍스트 입력, 한글 IME, 제출, 대화창 렌더링 시스템이 없다.
- `GameState::Dialogue`도 앱 상태로 등록되지 않는다.

## 12. 맵 전환과 스크립트 수명주기의 단절

Map01 On ID 9는 `MapTransition.schedule(2, Some((10, 10)))`을 호출한다. 그러나 이후 흐름은 끊겨 있다.

```mermaid
flowchart TD
    ON9["Map01 On ID 9"] --> SCHEDULE["MapTransition target_map_id = 2"]
    SCHEDULE --> EXPECTED["기대: Map01 on_unload"]
    EXPECTED --> EXPECTED2["기대: Map02Script 생성/on_load"]
    EXPECTED2 --> EXPECTED3["기대: CurrentMapScript 교체"]

    SCHEDULE -.-> ACTUAL["실제: 처리 시스템 미등록"]
    ACTUAL -.-> STOP["예약 값만 남음"]
```

[`systems/map_transition.rs`](../../avej-game/src/systems/map_transition.rs)의 함수 자체는 존재하지만 `GamePlugin`에 추가되지 않았다. 이 함수를 단순 등록해도 다음 문제가 남는다.

1. 코드의 `Map02Script`가 아니라 `map_loader::load_map(2)`로 JSON 파일을 읽는다.
2. `CurrentMapScript`를 교체하지 않아 이후 이벤트는 계속 Map01 스크립트에 전달된다.
3. `on_unload`와 새 스크립트의 `on_load`를 호출하지 않는다.
4. `LastTriggerTile`, `FocusCache`, `TimeEvents`를 초기화하지 않는다.
5. Map01이 예약한 `(10, 10)`은 코드 Map02의 10×10 좌표 범위 0..9 밖이다.
6. `MapData.map_id`를 코드 스크립트가 설정하지 않는다.

따라서 “전환 예약이 생성된다”와 “Map02의 맵 데이터, 렌더링, 스크립트가 활성화된다”는 별개의 상태다. 현재 확인되는 것은 전자뿐이다.

## 13. 현재 구현과 미완성 경계

### 현재 동작

- `Box<dyn MapScript>` 기반 맵별 로직 위임
- Map01 시작 로드와 이벤트 처리
- NPC 데이터의 엔티티 스폰
- NPC의 충돌, 포커스, Bresenham 3-ray 시야, 단계 밝기, 시간 애니메이션
- 인접 NPC에 `hello` 한 번을 보내는 단발 대화
- 도움맨2의 아이템/플래그 기반 열쇠 진행
- 응답 문자열의 `ConsoleLog` 출력

### 선언됐지만 미연결

- Map02/Map03를 선택하는 스크립트 팩토리
- `MapScript::on_unload`
- `DialogueState`
- `GameState::Dialogue`
- `talk_data::get_talk_response`
- `ui/dialogue.rs`의 실제 UI 및 플러그인 등록
- NPC 이름표, 이동, AI
- `NpcTilePosition`을 소비하는 시스템

### 구현이 필요한 부분

- 사용자 질문 문자열을 입력·편집·제출하는 UI와 한글 입력 경로
- 대화 시작/유지/종료 수명주기
- 대화 중 이동 및 액션 차단 정책
- `None` 응답의 기본 처리 또는 명시적 무응답 표시
- 맵 ID별 `MapScript` 생성과 안전한 교체
- 전환 시 맵 엔티티, 캐시, 시간 이벤트의 정리 정책
- Map02/Map03의 누락된 이벤트와 NPC 대화
- 대사 데이터의 단일 권위 소스 결정

## 14. 확장 시 의존 관계

```mermaid
flowchart LR
    NEWNPC["새 NPC 추가"] --> NPCDATA["MAP_NPCS 순서/좌표"]
    NEWNPC --> SPRITE["char_type와 아틀라스"]
    NEWNPC --> TALKID["on_talk의 NpcId 분기"]

    DIALOGUE["대화 UI 구현"] --> DSTATE["DialogueState 등록"]
    DIALOGUE --> GST["GameState::Dialogue 등록"]
    DIALOGUE --> INPUT["텍스트/IME 입력"]
    DIALOGUE --> SCRIPT["CurrentMapScript.on_talk"]

    NEWMAP["새 맵 추가"] --> MAPDATA["맵 데이터"]
    NEWMAP --> IMPL["MapScript 구현"]
    NEWMAP --> FACTORY["map_id → script 팩토리"]
    NEWMAP --> LIFE["on_unload/on_load 전환 수명주기"]
```

NPC 배열 순서가 곧 대화 ID이므로 중간에 NPC를 삽입하거나 순서를 바꾸면 기존 `on_talk` 분기도 함께 바뀐다. 장기적으로는 배열 인덱스와 별개의 명시적 `personal_id`를 데이터에 두는 편이 안전하지만, 현재 구조를 문서화할 때는 0-based 인덱스가 권위 값이다.
