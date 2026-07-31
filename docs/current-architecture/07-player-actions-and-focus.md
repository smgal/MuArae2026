# 플레이어 이동, 액션, 포커스 구조

> 기준: 2026-07-31의 `avej-game/src` 코드. 이 문서는 설계 의도가 아니라 현재 등록된 Bevy 시스템과 실제 호출 경로를 기준으로 설명한다.

## 1. 한눈에 보기

플레이어 조작은 세 흐름으로 나뉜다.

1. `FixedUpdate`의 `player_input_system`이 방향키를 읽어 이동과 충돌을 처리한다.
2. `Update`의 `focus_detection_system`이 플레이어가 향한 타일을 `FocusCache`에 저장한다.
3. 다음 `PreUpdate`의 `handle_map_triggers_exclusive`가 키보드 또는 UI 액션을 읽고 현재 `MapScript`를 호출한다.

```mermaid
flowchart LR
    KB["키보드 방향키"] --> MOVE["player_input_system<br/>FixedUpdate"]
    MAP["MapData.tiles"] --> MOVE
    NPC["NPC TilePosition"] --> MOVE
    MOVE --> PT["Player Transform"]
    MOVE --> TP["Player TilePosition"]
    MOVE --> DIR["Direction / InputDirection"]

    TP --> FOCUS["focus_detection_system<br/>Update"]
    DIR --> FOCUS
    MAP --> FOCUS
    NPC --> FOCUS
    FOCUS --> CACHE["FocusCache"]
    FOCUS --> TARGET["FocusTarget"]
    TARGET --> HIGHLIGHT["focus_highlight_system"]

    CACHE --> TRIGGER["handle_map_triggers_exclusive<br/>PreUpdate"]
    ACTKEY["A / Enter / Space<br/>W / S / R"] --> TRIGGER
    UIQ["UiActionQueue"] --> TRIGGER
    TRIGGER --> SCRIPT["CurrentMapScript"]
```

현재 중요한 특징은 다음과 같다.

- 이동 입력은 **방향키만** 사용한다. `WASD` 변환 함수는 선언되어 있지만 이동 시스템에서 호출하지 않는다.
- 상호작용은 플레이어가 서 있는 타일이 아니라 `FocusCache`가 가리키는 인접 타일을 대상으로 한다.
- `A`, `Enter`, `Space`, UI의 `액션` 버튼은 포커스 종류에 맞는 동작을 자동 선택하는 범용 액션이다.
- `W`, `S`, `R`과 `대화`, `탐색`, `보다` 버튼은 포커스 종류가 정확히 일치할 때만 동작한다.
- 현재 `GameState`에 따른 실행 조건이 없으므로 인벤토리 UI가 열려 있어도 이동과 액션 시스템은 계속 실행된다.

## 2. 관련 파일과 역할

| 파일 | 주요 타입/함수 | 현재 역할 | 상태 |
|---|---|---|---|
| [`components/player.rs`](../../avej-game/src/components/player.rs) | `Player`, `TilePosition`, `Direction`, `InputDirection` | 플레이어 식별, 타일 위치, 실제 이동 방향, 최근 입력 방향 | 사용 중 |
| [`components/focus.rs`](../../avej-game/src/components/focus.rs) | `FocusType`, `FocusTarget`, `FocusCache`, `FocusHighlight` | 상호작용 후보와 하이라이트 상태 | 사용 중 |
| [`systems/player_movement.rs`](../../avej-game/src/systems/player_movement.rs) | `player_input_system` | 방향키 이동, 맵/NPC 사전 충돌 검사, 좌표 동기화 | 사용 중 |
| [`systems/collision.rs`](../../avej-game/src/systems/collision.rs) | `world_to_tile`, `tile_to_world`, `check_moveable_rect_with_npcs` | 좌표 변환과 플레이어 사각형 충돌 검사 | 사용 중 |
| [`systems/focus_system.rs`](../../avej-game/src/systems/focus_system.rs) | `focus_detection_system` | 입력/이동 방향 앞의 NPC, 문, 이벤트 탐색 | 사용 중 |
| [`systems/focus_highlight.rs`](../../avej-game/src/systems/focus_highlight.rs) | `focus_highlight_system` | 포커스 타일의 색상 테두리 생성 | 사용 중 |
| [`maps/mod.rs`](../../avej-game/src/maps/mod.rs) | `handle_map_triggers_exclusive` | On/Time/키보드/UI 트리거를 현재 맵 스크립트로 전달 | 사용 중 |
| [`ui/input.rs`](../../avej-game/src/ui/input.rs) | `ButtonAction`, `UiActionQueue`, `input_ui_system` | UI 버튼 클릭을 큐에 기록 | 사용 중 |
| [`systems/action_system.rs`](../../avej-game/src/systems/action_system.rs) | 없음 | 예전 액션 시스템의 자리만 남아 있음 | 폐기됨 |
| [`systems/collision.rs`](../../avej-game/src/systems/collision.rs) | `player_collision_system` | 이동 후 중심 타일이 이동 가능할 때 `TilePosition` 재동기화 | 보조 사용 |
| [`core/game_state.rs`](../../avej-game/src/core/game_state.rs) | `GameState` | 메뉴/게임/대화/인벤토리/일시정지 상태 모델 | 미등록·미사용 |

## 3. 플레이어 데이터 모델

Rust/Bevy에서는 전통적인 하나의 `Player` 클래스가 모든 상태를 소유하지 않는다. 플레이어 엔티티 하나에 여러 컴포넌트를 조합한다.

```mermaid
classDiagram
    class Player {
        String name
        Vec2 movement_accumulator
    }
    class TilePosition {
        u32 x
        u32 y
    }
    class Transform {
        Vec3 translation
    }
    class Direction {
        Down
        Right
        Up
        Left
    }
    class InputDirection {
        Vec2 value
    }
    class PlayerAbility {
        i32 strength
        i32 intelligence
        i32 dexterity
        i32 charisma
        i32 luck
    }
    class PlayerParameter {
        i32 hp
        i32 mp
        i32 gold
    }
    class Inventory {
        Vec~Item~ items
    }
    class PlayerSpriteAnimation {
        u32 phase
    }

    Player "1" *-- "1" TilePosition
    Player "1" *-- "1" Transform
    Player "1" *-- "1" Direction
    Player "1" *-- "1" InputDirection
    Player "1" *-- "1" PlayerAbility
    Player "1" *-- "1" PlayerParameter
    Player "1" *-- "1" Inventory
    Player "1" *-- "1" PlayerSpriteAnimation
```

`spawn_player`가 넣는 초기값은 다음과 같다.

| 컴포넌트 | 초기값 |
|---|---|
| `Player.name` | `"Player"` |
| `Player.movement_accumulator` | `Vec2::ZERO` |
| `TilePosition` | 맵 중앙 `(width / 2, height / 2)` |
| `Direction` | `Down` |
| `InputDirection` | `(0, -1)`, 즉 타일 좌표계에서 아래쪽 |
| `PlayerAbility` | 모든 능력치 10 |
| `PlayerParameter` | HP 100, MP 50, Gold 0 |
| `Inventory` | 빈 목록 |

`movement_accumulator`는 현재 이동 코드에서 읽거나 갱신하지 않는다. 픽셀 이동은 `Transform.translation`에 직접 누적된다.

## 4. 입력 매핑의 실제 상태

### 4.1 이동과 상호작용 키

| 입력 | 실제 동작 | 처리 위치 | 비고 |
|---|---|---|---|
| `↑ ↓ ← →` | 이동 | `player_input_system` | 대각선 동시 입력 허용 |
| `A` | 현재 포커스의 범용 액션 | `handle_map_triggers_exclusive` | 이동용 `A`가 아님 |
| `Enter`, `Space` | 현재 포커스의 범용 액션 | 같은 함수 | `A`와 동일 |
| `W` | Talk 포커스일 때 `hello` 대화 | 같은 함수 | 이동용 `W`가 아님 |
| `S` | Search 포커스일 때 검색 이벤트 실행 | 같은 함수 | 이동용 `S`가 아님 |
| `R` | Look 포커스일 때 Read 이벤트 실행 | 같은 함수 | 현재 Look 전용 키 |
| `I` | 인벤토리 오버레이 열기/닫기 | `inventory_ui_system` | UI `인벤` 버튼과 별도 경로 |
| `L` | 두 로그에 테스트 문구 추가 | `test_log_system` | 개발용 임시 기능 |
| `PageUp`, `PageDown` | 두 로그 창을 동시에 스크롤 | 콘솔 스크롤 시스템 | 호버 구분 없음 |
| `Esc` | 프로세스 즉시 종료 | `handle_esc_exit` | 메뉴/일시정지 전환이 아님 |
| `Q`, `Z` | 없음 | 없음 | Map01 튜토리얼 문구와 불일치 |

`Direction::from_keycode`는 `WASD`도 방향으로 변환할 수 있게 작성되어 있으나 호출 지점이 없다. 따라서 함수의 존재만으로 `WASD` 이동이 지원된다고 보면 안 된다.

### 4.2 UI 버튼

```mermaid
flowchart TD
    CLICK["Interaction::Pressed"] --> INPUTUI["input_ui_system"]
    INPUTUI --> QUEUE["UiActionQueue.actions.push"]
    QUEUE --> NEXT["handle_map_triggers_exclusive가 drain"]
    NEXT --> TYPE{버튼 종류}
    TYPE -->|Action| UNIVERSAL["포커스 종류에 맞춰 실행"]
    TYPE -->|Look / Talk / Search| SPECIAL["같은 종류의 포커스일 때만 실행"]
    TYPE -->|Inventory| INVLOG["로그만 출력"]
    TYPE -->|System| SYSLOG["설정 예정 로그만 출력"]
```

UI 클릭은 `Update`에 큐를 채우고 트리거 소비는 `PreUpdate`이므로, 정상 프레임 순서에서는 다음 프레임의 `PreUpdate`에서 소비된다. 큐는 매번 `drain(..)`되며, 같은 종류를 한 프레임에 여러 번 눌러도 로컬 `bool` 하나로 합쳐진다.

## 5. 이동 처리

### 5.1 계산 순서

`player_input_system`은 60 Hz `FixedUpdate`에 등록되어 있다. 속도는 초당 120 px, 고정 시간 간격은 `1 / 60`초다.

```mermaid
flowchart TD
    START["FixedUpdate 시작"] --> READ["방향키 pressed 읽기"]
    READ --> NONE{입력이 있는가?}
    NONE -->|아니오| RETURN["위치와 방향 유지"]
    NONE -->|예| RAW["InputDirection에 원시 벡터 저장"]
    RAW --> NORM["벡터 정규화 × 120 × 1/60"]
    NORM --> TRYX["X축 후보 위치 검사"]
    TRYX --> XOK{맵 4코너와 NPC 충돌 없음?}
    XOK -->|예| APPLYX["X 적용"]
    XOK -->|아니오| KEEPX["X 유지"]
    APPLYX --> TRYY["결정된 X에서 Y축 후보 검사"]
    KEEPX --> TRYY
    TRYY --> YOK{맵 4코너와 NPC 충돌 없음?}
    YOK -->|예| APPLYY["Y 적용"]
    YOK -->|아니오| KEEPY["Y 유지"]
    APPLYY --> FACE["실제 dx/dy로 Direction 갱신"]
    KEEPY --> FACE
    FACE --> TILE["world_to_tile로 TilePosition 갱신"]
```

대각선 입력은 먼저 정규화된다. 따라서 단일 축 이동은 한 고정 틱에 2 px이지만 대각선의 각 축 성분은 약 1.414 px이다. X와 Y를 따로 검사하기 때문에 한 축이 막혀도 다른 축으로 미끄러지는 벽면 슬라이딩이 가능하다.

### 5.2 방향 상태 두 종류

```mermaid
stateDiagram-v2
    [*] --> InputReceived
    InputReceived --> InputDirectionUpdated: 방향키가 눌림
    InputDirectionUpdated --> MovementAccepted: 충돌 없음
    InputDirectionUpdated --> MovementBlocked: 충돌 발생
    MovementAccepted --> DirectionUpdated: 실제 dx 또는 dy 기준
    MovementBlocked --> DirectionPreserved: 마지막 실제 이동 방향 유지
    DirectionUpdated --> [*]
    DirectionPreserved --> [*]
```

- `InputDirection`은 **누른 방향**이다. 이동이 막혀도 바뀌며, 키를 놓은 뒤에도 마지막 값이 남는다.
- `Direction`은 **실제로 움직인 방향**이다. 이동이 전부 막히면 이전 값을 유지한다.
- 포커스 시스템은 먼저 `InputDirection`, 그 다음 `Direction`을 사용한다. 그래서 벽에 막힌 상태에서도 누른 쪽의 오브젝트를 가리킬 수 있다.

실제 이동량의 X/Y 절댓값이 같으면 Y 방향을 선택한다. 대각선 이동에서는 보통 마지막 얼굴 방향이 위 또는 아래가 된다. 단, 한 축만 통과했다면 통과한 축 방향이 된다.

## 6. 충돌과 좌표계

### 6.1 좌표 변환

맵 배열은 왼쪽 위가 원점이고 Y가 아래로 증가한다. Bevy 월드는 Y가 위로 증가한다.

```mermaid
flowchart LR
    TILE["타일 좌표 (tx, ty)<br/>원점: 좌상단"] -->|tile_to_world| WORLD["월드 좌표 (x, y)<br/>원점: 좌하단 방향"]
    WORLD -->|world_to_tile| TILE
```

변환식은 다음과 같다.

```text
world_x = tile_x * TILE_WIDTH + TILE_WIDTH / 2
world_y = (map_height - tile_y - 1) * TILE_HEIGHT + TILE_HEIGHT / 2

tile_x = world_x / TILE_WIDTH
tile_y = (map_height * TILE_HEIGHT - world_y) / TILE_HEIGHT
```

타일 크기는 28×32 px이다.

### 6.2 플레이어 사각형 검사

플레이어 충돌 사각형의 반너비는 12 px, 반높이는 14 px이다. 후보 중심 위치에서 네 모서리를 타일 좌표로 변환한다.

```mermaid
flowchart TD
    CENTER["후보 월드 중심"] --> CORNERS["좌상 / 우상 / 우하 / 좌하 계산"]
    CORNERS --> EACH["각 모서리를 world_to_tile"]
    EACH --> VALID{맵 범위 안인가?}
    VALID -->|아니오| BLOCK["이동 거부"]
    VALID -->|예| TILEID["MapData.get_tile"]
    TILEID --> MOVEABLE{is_moveable_tile?}
    MOVEABLE -->|아니오| BLOCK
    MOVEABLE -->|예| NPCPOS{NPC 타일과 겹치는가?}
    NPCPOS -->|예| BLOCK
    NPCPOS -->|아니오| NEXT{모든 모서리 완료?}
    NEXT -->|아니오| EACH
    NEXT -->|예| ALLOW["이동 허용"]
```

이동 가능한 타일은 바닥 0..13, 계단 14..17, 그리고 열린 문 37/39/41/43이다. NPC 충돌은 모든 NPC의 `TilePosition`을 `HashSet<(u32, u32)>`으로 만든 뒤 플레이어 사각형 모서리가 그 타일에 들어가는지 확인한다.

`player_collision_system`도 `Update`에 등록되어 있지만 충돌 시 플레이어를 되돌리지 않는다. 중심 타일이 이동 가능할 때만 `TilePosition`을 다시 쓰는 보조 동기화 시스템이다. 실질적으로 이동을 차단하는 곳은 이동 전에 호출하는 `check_moveable_rect_with_npcs`다.

## 7. 포커스 탐색

### 7.1 포커스 데이터

```mermaid
classDiagram
    class FocusCache {
        Option last_target
        FocusType focus_type
        Option event_id
        Option npc_id
    }
    class FocusTarget {
        u32 tile_x
        u32 tile_y
        FocusType focus_type
    }
    class FocusType {
        None
        Look
        Search
        Talk
        Action
        Open
    }
    class FocusHighlight

    FocusCache --> FocusType
    FocusTarget --> FocusType
    FocusTarget --> FocusHighlight : 렌더 입력
```

- `FocusCache`는 리소스 하나이며 트리거가 실제로 읽는 권위 상태다.
- `FocusTarget`은 매 업데이트마다 기존 엔티티를 제거하고 필요하면 새로 스폰하는 렌더용 컴포넌트다.
- `FocusHighlight`는 네 개의 얇은 사각형 스프라이트로 구성된 테두리다. 매 업데이트마다 기존 하이라이트를 제거하고 다시 만든다.

### 7.2 대상 타일 선택

```mermaid
flowchart TD
    PLAYER["Player TilePosition"] --> RAW["InputDirection을 타일 dx/dy로 변환"]
    RAW --> DIRECT["직접 입력 대상 타일"]
    DIRECT --> INBOUNDS{맵 범위 안인가?}
    INBOUNDS -->|예| HASFOCUS{NPC/문/이벤트가 있는가?}
    HASFOCUS -->|예| PICKDIRECT["직접 입력 타일 선택"]
    HASFOCUS -->|아니오| FALLBACK["Direction.to_delta 사용"]
    INBOUNDS -->|아니오| FALLBACK
    FALLBACK --> FACEPOS["실제 얼굴 방향의 인접 타일"]
    FACEPOS --> FACEVALID{맵 범위 안인가?}
    FACEVALID -->|예| PICKFACE["이벤트가 없어도 후보로 선택"]
    FACEVALID -->|아니오| CLEAR["캐시 초기화"]
    PICKDIRECT --> EVALUATE["타일 내용 평가"]
    PICKFACE --> EVALUATE
```

직접 입력은 대각선을 그대로 허용한다. 대각선 타일에 상호작용 대상이 있으면 대각선 포커스가 선택된다. 없다면 실제 얼굴 방향의 상하좌우 한 칸으로 폴백한다.

음수 좌표는 `.max(0)`으로 0에 고정된다. 따라서 맵의 왼쪽 또는 위쪽 경계에서 바깥쪽을 향하면 플레이어와 같은 경계 타일이 후보가 될 수 있다. 오른쪽/아래쪽은 범위 검사에서 탈락한다.

### 7.3 같은 타일 안에서의 우선순위

```mermaid
flowchart TD
    POS["후보 타일"] --> NPCQ{NPC가 있는가?}
    NPCQ -->|예| TALK["Talk + npc_id"]
    NPCQ -->|아니오| DOORQ{타일 ID가 36..43인가?}
    DOORQ -->|예| OPENEVENT["같은 위치의 첫 Open 이벤트 검색"]
    OPENEVENT --> OPEN["Open + event_id 또는 None"]
    DOORQ -->|아니오| EVENTSCAN["MapData.events를 앞에서부터 순회"]
    EVENTSCAN --> SUPPORTED{첫 Read/Search/Action/Open 이벤트인가?}
    SUPPORTED -->|Search| SEARCH["Search + event_id"]
    SUPPORTED -->|Read| LOOK["Look + event_id"]
    SUPPORTED -->|Action| ACTION["Action + event_id"]
    SUPPORTED -->|Open| OPEN2["Open + event_id"]
    SUPPORTED -->|없음| NONE["None"]
```

코드 주석에는 Search → Look → Action 우선순위라고 적혀 있지만, 실제 구현은 이벤트 목록을 한 번 순회하면서 지원되는 첫 이벤트를 즉시 반환한다. 한 타일에 여러 이벤트가 있으면 `MapData.events`의 배열 순서가 실질적인 우선순위다. 단, NPC와 문 타일 검사는 이벤트 목록보다 항상 먼저다.

문 타일에서는 다른 종류의 이벤트보다 Open 처리가 우선한다. Open 이벤트가 없으면 `event_id = None`인 Open 포커스로 저장되어 범용 액션 시 타일 ID를 `tile_id ^ 1`로 토글한다.

### 7.4 캐시 갱신 조건

`FocusCache`는 대상 좌표가 바뀐 경우에만 NPC/타일/이벤트를 다시 평가한다.

```mermaid
stateDiagram-v2
    [*] --> NoTarget
    NoTarget --> NewTarget: 유효 후보 발견
    NewTarget --> Evaluate: last_target와 다름
    Evaluate --> Focused: 상호작용 대상 있음
    Evaluate --> EmptyCached: 대상 없음
    Focused --> Reuse: 좌표 동일
    EmptyCached --> Reuse: 좌표 동일
    Reuse --> NewTarget: 좌표 변경
    Reuse --> Reuse: 좌표 동일
    NewTarget --> NoTarget: 범위 밖
```

따라서 같은 좌표의 타일 ID, 이벤트, NPC가 런타임 중 바뀌어도 좌표가 그대로라면 캐시를 즉시 재평가하지 않는다. 문은 토글 전후 모두 Open 포커스라 눈에 잘 드러나지 않지만, 동적 NPC 스폰/삭제나 이벤트 교체를 추가할 때는 무효화 조건이 더 필요하다.

## 8. 액션 디스패치

### 8.1 FocusType과 이벤트 매핑

| `FocusType` | 범용 액션 결과 | 전용 입력 | `MapScript` 호출 |
|---|---|---|---|
| `Talk` | NPC에게 `"hello"` 전달 | `W`, UI `대화` | `on_talk(world, npc_id, "hello")` |
| `Search` | 검색 이벤트 | `S`, UI `탐색` | `on_event(world, Search, event_id)` |
| `Look` | 읽기 이벤트 | `R`, UI `보다` | `on_event(world, Read, event_id)` |
| `Action` | 일반 액션 이벤트 | 없음 | `on_event(world, Action, event_id)` |
| `Open` + event ID | 맵별 문 이벤트 | 없음 | `on_event(world, Open, event_id)` |
| `Open` + event ID 없음 | 자동 문 토글 | 없음 | `set_tile_and_update_sprite(..., tile_id ^ 1)` |
| `None` | 아무 동작 없음 | 없음 | 호출 없음 |

`ReadQuery`와 `SearchQuery`는 `EventType`과 Map01 처리 코드에는 존재하지만 현재 입력/포커스 경로에서는 생성되지 않는다.

### 8.2 실행 시퀀스

```mermaid
sequenceDiagram
    participant User as 사용자
    participant Trigger as handle_map_triggers_exclusive
    participant Cache as FocusCache
    participant Script as CurrentMapScript
    participant Log as ConsoleLog

    User->>Trigger: A / Enter / Space 또는 UI Action
    Trigger->>Cache: focus_type, event_id, npc_id 조회
    alt Talk
        Trigger->>Script: on_talk(npc_id, "hello")
        Script-->>Trigger: Option<String>
        opt 응답이 Some
            Trigger->>Log: "NPC: 응답" 추가
        end
    else Search / Look / Action / evented Open
        Trigger->>Script: on_event(EventType, event_id)
    else event 없는 Open
        Trigger->>Trigger: tile_id XOR 1
        Trigger->>Trigger: MapData와 스프라이트 즉시 갱신
    end
```

트리거 수집 뒤 `world.resource_scope`를 사용하는 이유는 `CurrentMapScript`를 가변 대여하면서도 스크립트에 전체 `&mut World`를 넘기기 위해서다. 이 구조 덕분에 맵 스크립트는 로그, 인벤토리, 이벤트 플래그, 타일 등을 직접 변경할 수 있다.

## 9. 프레임 스케줄과 지연 특성

등록 상태는 다음과 같다.

```mermaid
sequenceDiagram
    participant Pre as PreUpdate
    participant Fixed as FixedUpdate
    participant Update as Update
    participant Post as PostUpdate

    Pre->>Pre: 이전 위치로 On 이벤트 검사
    Pre->>Pre: 이전 Update의 FocusCache와 UiActionQueue 소비
    Fixed->>Fixed: 방향키 이동과 TilePosition 갱신
    Update->>Update: 새 위치/방향으로 FocusCache 계산
    Update->>Update: UI 클릭을 UiActionQueue에 기록
    Update->>Update: 스프라이트/하이라이트/로그 갱신
    Post->>Post: 카메라 viewport 갱신
```

이 배치로 인해 다음 특성이 생긴다.

- `On` 이벤트는 `FixedUpdate` 이동보다 먼저 검사되므로 새 타일 도착을 다음 프레임 `PreUpdate`에서 감지한다.
- 포커스 계산도 액션 소비보다 뒤에 있으므로 액션은 직전 `Update`에서 계산한 캐시를 사용한다.
- UI 버튼 큐 역시 클릭을 감지한 다음 프레임에 소비된다.
- `focus_detection_system`과 `focus_highlight_system` 사이에 `.chain()` 또는 명시적 순서 제약이 없다. 둘 다 `Commands`를 사용하므로 하이라이트는 렌더용 엔티티의 지연 적용을 전제로 동작한다.

## 10. 현재 구현과 미완성 경계

### 현재 동작하는 부분

- 방향키 기반 연속 이동과 대각선 이동
- 맵 타일 및 NPC 충돌
- 마지막 입력 방향/실제 이동 방향을 이용한 인접 타일 포커스
- NPC, 문, Search, Read, Action 이벤트 구분
- 타입별 포커스 테두리 색상
- 범용 액션과 세 전용 액션 입력
- `On` 타일 진입 및 `Time` 이벤트의 `MapScript` 위임

### 선언은 있으나 연결되지 않은 부분

- `GameState`와 상태별 시스템 실행 조건
- `Direction::from_keycode`를 통한 WASD 이동
- `Player.movement_accumulator`
- `EventType::ReadQuery`, `SearchQuery`를 만드는 입력 흐름
- [`systems/action_system.rs`](../../avej-game/src/systems/action_system.rs)의 독립 액션 시스템
- [`systems/event_manager.rs`](../../avej-game/src/systems/event_manager.rs)의 `find_events_at_position`을 사용하는 런타임 흐름

### 현재 주의할 점

- 튜토리얼이 설명하는 `Q`, `Z` 키는 구현되어 있지 않다.
- UI의 `인벤`, `설정` 버튼은 실제 화면을 전환하지 않는다.
- 포커스 캐시는 좌표만 키로 사용하므로 같은 좌표의 내용 변경을 놓칠 수 있다.
- 한 타일에 복수 이벤트가 있으면 문서상 타입 우선순위가 아니라 배열 순서가 결과를 정한다.
- 인벤토리/대화 UI가 열려도 이동과 액션이 차단되지 않는다.
- 맵 전환 시 `LastTriggerTile`과 `FocusCache`를 초기화하는 연결이 아직 없다.

## 11. 변경 시 함께 확인할 연결점

```mermaid
flowchart LR
    INPUTCHANGE["입력 변경"] --> MOVEFILE["player_movement.rs"]
    INPUTCHANGE --> MAPSMOD["maps/mod.rs"]
    INPUTCHANGE --> UIINPUT["ui/input.rs"]

    NEWFOCUS["새 포커스 종류"] --> FCOMP["components/focus.rs"]
    NEWFOCUS --> FSYS["focus_system.rs"]
    NEWFOCUS --> FHIGH["focus_highlight.rs"]
    NEWFOCUS --> MAPSMOD
    NEWFOCUS --> THEME["theme / ScreenColorMask palette"]

    COLLISIONCHANGE["충돌 규칙 변경"] --> TILES["core/tiles.rs"]
    COLLISIONCHANGE --> COLLISION["systems/collision.rs"]
    COLLISIONCHANGE --> MOVEFILE
```

입력, 포커스, 이벤트 디스패치는 서로 다른 스케줄에 나뉘어 있으므로 하나를 바꿀 때 키 매핑뿐 아니라 캐시 갱신 시점과 `PreUpdate`/`FixedUpdate`/`Update` 순서까지 함께 확인해야 한다.
