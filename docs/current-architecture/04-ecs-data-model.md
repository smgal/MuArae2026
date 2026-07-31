# ECS 데이터 모델

## 1. 이 프로젝트에서 ECS를 사용하는 방식

AVEJ 포팅은 Bevy ECS의 세 가지 축을 사용한다.

- **Entity**: 플레이어, NPC, 타일, 그림자, UI Node처럼 World에 존재하는 개체의 ID
- **Component**: Entity별 데이터와 역할 표식
- **Resource**: World 전체가 하나만 공유하는 상태, 레지스트리, 큐

시스템은 Query로 Component를 읽고 쓰며, `Res`/`ResMut`로 Resource를 읽고 쓴다.

```mermaid
flowchart LR
    System["System"] -->|Query| Entity["Entity"]
    Entity --> Component["Components"]
    System -->|Res / ResMut| Resource["Resources"]
    System -->|Commands| Spawn["Entity 생성·삭제\nComponent 추가·제거"]
```

## 2. 대표 Entity 조합

### 플레이어 Entity

```mermaid
classDiagram
    class PlayerEntity
    class Player {
        name
        movement_accumulator
    }
    class Transform
    class TilePosition {
        x
        y
    }
    class Direction
    class InputDirection
    class PlayerSpriteAnimation
    class Sprite
    class PlayerAbility
    class PlayerParameter
    class Inventory

    PlayerEntity *-- Player
    PlayerEntity *-- Transform
    PlayerEntity *-- TilePosition
    PlayerEntity *-- Direction
    PlayerEntity *-- InputDirection
    PlayerEntity *-- PlayerSpriteAnimation
    PlayerEntity *-- Sprite
    PlayerEntity *-- PlayerAbility
    PlayerEntity *-- PlayerParameter
    PlayerEntity *-- Inventory
```

플레이어에는 `MapEntity`가 없다. 현재 맵이 바뀔 때 플레이어를 보존하고 위치만 옮기려는 구조와 맞는다.

### NPC Entity

```mermaid
classDiagram
    class NpcEntity
    class Npc {
        name
        char_type
    }
    class NpcId
    class NpcTilePosition
    class TilePosition
    class NpcSpriteAnimation
    class NpcLineOfSight {
        rays_reached
    }
    class Sprite
    class Transform
    class MapEntity

    NpcEntity *-- Npc
    NpcEntity *-- NpcId
    NpcEntity *-- NpcTilePosition
    NpcEntity *-- TilePosition
    NpcEntity *-- NpcSpriteAnimation
    NpcEntity *-- NpcLineOfSight
    NpcEntity *-- Sprite
    NpcEntity *-- Transform
    NpcEntity *-- MapEntity
```

NPC는 `NpcTilePosition`과 공용 `TilePosition`을 둘 다 가진다. 포커스와 이동 충돌은 공용 `TilePosition`을 사용하고, `NpcTilePosition`은 NPC 전용 의미를 보존한다. NPC 가시성은 타일 `ProcessMap` 쿼리에서 제외되며, 별도 `npc_line_of_sight_system`이 플레이어/NPC `Transform` 사이의 Bresenham 3-ray 결과를 `NpcLineOfSight`와 `Visibility`에 기록한다.

### 타일 Entity

```mermaid
classDiagram
    class TileEntity
    class Sprite
    class Transform
    class TilePosition
    class MapEntity
    class ShadowCaster
    class TileAnimation

    TileEntity *-- Sprite
    TileEntity *-- Transform
    TileEntity *-- TilePosition
    TileEntity *-- MapEntity
    TileEntity o-- ShadowCaster : 차폐 타일만
    TileEntity o-- TileAnimation : 21~26만
```

### 그림자 Entity

```mermaid
classDiagram
    class ShadowEntity
    class Mesh2d
    class MeshMaterial2d
    class Transform
    class Shadow
    class MapEntity

    ShadowEntity *-- Mesh2d
    ShadowEntity *-- MeshMaterial2d
    ShadowEntity *-- Transform
    ShadowEntity *-- Shadow
    ShadowEntity *-- MapEntity
```

`ShadowCaster.shadow_entity`가 자신이 만든 별도 Shadow Entity의 ID를 보관한다.

### 포커스 표시 Entity

`focus_detection_system`은 논리 타겟 Entity를 만들고, `focus_highlight_system`은 네 개의 선 Sprite를 만든다.

```mermaid
flowchart LR
    Cache["FocusCache Resource"] --> Target["FocusTarget Entity"]
    Target --> HighlightSystem["focus_highlight_system"]
    HighlightSystem --> Top["FocusHighlight Top"]
    HighlightSystem --> Bottom["FocusHighlight Bottom"]
    HighlightSystem --> Left["FocusHighlight Left"]
    HighlightSystem --> Right["FocusHighlight Right"]
```

FocusTarget과 FocusHighlight에는 현재 `MapEntity`가 없다. 매 Update마다 기존 Entity를 제거하고 다시 생성하는 수명 모델이다.

## 3. Component 카탈로그

### 식별 및 분류

| Component | 부착 대상 | 의미 |
|---|---|---|
| `Player` | 플레이어 1개 | 플레이어 식별 및 이름 |
| `Npc` | NPC | NPC 식별, 이름, 캐릭터 타입 |
| `NpcId` | NPC | 현재 맵 NPC 배열의 0-based personal ID |
| `MapEntity` | 타일, NPC, 그림자 | 맵 수명에 종속됨 |
| `MainCamera` | 맵 카메라 | UI 카메라와 구분 |
| `FocusTarget` | 임시 논리 타겟 | 선택된 타일과 상호작용 타입 |
| `FocusHighlight` | 임시 테두리 Sprite | 제거 대상을 표시 |

### 위치 및 방향

| Component | 좌표계 | 변경자 | 소비자 |
|---|---|---|---|
| `Transform` | Bevy 월드, Y+ 위 | 이동/스폰/카메라 | 렌더, 카메라, NPC LOS, 그림자 |
| `TilePosition` | 맵 배열, Y+ 아래 | 이동/스폰/전환 | 이벤트, 포커스, 타일 `ProcessMap`, 충돌 |
| `NpcTilePosition` | 맵 배열 | NPC 스폰 | 현재 제한적 사용 |
| `Direction` | 4방향 | 실제 이동 결과 | 포커스, 플레이어 저장 |
| `InputDirection` | 월드 방향 Vec2 | 현재 눌린 방향키 | 대각선 포커스 우선 탐색 |

### 게임 데이터

| Component | 필드 | 현재 용도 |
|---|---|---|
| `Inventory` | `Vec<Item>` | 퀘스트 분기, 인벤토리 UI, 저장 |
| `PlayerParameter` | hp, mp, gold | 상태 UI; 일부 저장값은 아직 하드코딩 |
| `PlayerAbility` | 5개 능력치 | 스폰은 되나 게임 규칙에서 미사용 |
| `PlayerSpriteAnimation` | phase | 시간 기반 프레임 |
| `NpcSpriteAnimation` | phase | NPC별 다른 애니메이션 위상 |
| `NpcLineOfSight` | `rays_reached` | NPC 중심·양측 세 ray 중 도달한 수 0~3; 표시 여부와 밝기 입력 |
| `TileAnimation` | pattern, timer, index | 특정 타일 Sprite rect 순환 |
| `ShadowCaster` | `shadow_entity` | 대응 그림자 Entity를 보관해 메시와 가시성을 재사용 |

### UI 마커

| Component | 대상 |
|---|---|
| `MapViewMarker` | 메인 카메라가 렌더링될 UI 영역 |
| `InputButton` | 액션 버튼과 `ButtonAction` 매핑 |
| `StatusTextHp/Mp/Name` | 상태 텍스트 Query 분리 |
| `ConsoleViewport`, `ActionLogViewport` | 로그 클리핑 영역 |
| `ConsoleScrollContainer`, `ActionLogScrollContainer` | 이동 가능한 로그 내용 |
| `LogRenderState` | 이미 렌더한 메시지 수 |
| `InventoryUiRoot` | 인벤토리 열림 여부를 Entity 존재로 표현 |

## 4. Resource 카탈로그와 소유 관계

```mermaid
classDiagram
    class GameWorld
    class MapData
    class CurrentMapScript
    class LastTriggerTile
    class EventFlags
    class TimeEvents
    class FocusCache
    class MapTransition
    class ScreenColorMask
    class TileSheet
    class ItemRegistry
    class InventoryActionQueue
    class UiActionQueue
    class ConsoleLog
    class ActionLog

    GameWorld *-- MapData
    GameWorld *-- CurrentMapScript
    GameWorld *-- LastTriggerTile
    GameWorld *-- EventFlags
    GameWorld *-- TimeEvents
    GameWorld *-- FocusCache
    GameWorld *-- MapTransition
    GameWorld *-- ScreenColorMask
    GameWorld *-- TileSheet
    GameWorld *-- ItemRegistry
    GameWorld *-- InventoryActionQueue
    GameWorld *-- UiActionQueue
    GameWorld *-- ConsoleLog
    GameWorld *-- ActionLog
```

`LastTriggerTile`, `MapData`, `TileSheet`는 Startup 또는 최초 사용 시 삽입된다. 나머지 주요 리소스는 `GamePlugin::build`에서 초기화된다.

### 도메인 상태 Resource

| Resource | 수명 | 역할 |
|---|---|---|
| `MapData` | 현재 맵 | 타일, 이벤트, NPC 배치 |
| `CurrentMapScript` | 현재 맵 | 맵별 동작 구현체 |
| `LastTriggerTile` | 앱 수명 중 최초 사용부터 유지 | 같은 타일의 On 이벤트 중복 방지; 현재 전환 시 초기화 경로 없음 |
| `EventFlags` | 게임 세션/저장 대상 | 스토리·퀘스트 플래그 |
| `TimeEvents` | 게임 세션 | 20Hz tick 기반 지연 이벤트 |
| `FocusCache` | 게임 세션 | 현재 전방 상호작용 후보 |
| `MapTransition` | 요청이 처리될 때까지 | 목표 맵·목표 좌표 |

### 표현 및 레지스트리 Resource

| Resource | 역할 |
|---|---|
| `ScreenColorMask` | Sprite 틴트와 UI/포커스 팔레트 |
| `TileSheet` | 내장 BMP `Image`와 타일 ID rect 계산 |
| `ItemRegistry` | 아이템 표시 이름과 설명 |
| `ConsoleLog` | 대화·이벤트 메시지 데이터 |
| `ActionLog` | 독백·튜토리얼 메시지 데이터 |

### 명령 큐 Resource

```mermaid
flowchart LR
    UIButton["InputButton"] --> UIQ["UiActionQueue"]
    UIQ --> Trigger["handle_map_triggers_exclusive"]

    MapScript["MapScript"] --> IQ["InventoryActionQueue"]
    IQ --> InventorySystem["inventory_system"]
    InventorySystem --> Inventory["Player.Inventory"]
```

명령 큐는 Bevy Event 대신 `Vec`를 가진 Resource로 구현되어 있다. 생산자는 `push`, 소비자는 `drain(..)`을 호출한다.

## 5. 핵심 도메인 타입 관계

```mermaid
classDiagram
    class MapData {
        map_id u32
        width u32
        height u32
        tiles Vec
        events Vec
        npcs Vec
    }
    class MapEvent {
        pos tuple
        event_type EventType
        id i32
        flag i32
    }
    class NPCSpawn {
        char_type i32
        pos tuple
        name String
    }
    class EventType {
        <<enumeration>>
        On
        Open
        Read
        ReadQuery
        Search
        SearchQuery
        Action
        Time
    }
    MapData *-- MapEvent
    MapData *-- NPCSpawn
    MapEvent --> EventType
```

```mermaid
classDiagram
    class FocusCache {
        last_target Option
        focus_type FocusType
        event_id Option
        npc_id Option
    }
    class FocusType {
        <<enumeration>>
        None
        Look
        Search
        Talk
        Action
        Open
    }
    class MapEvent
    class NpcId
    FocusCache --> FocusType
    FocusCache ..> MapEvent : event_id
    FocusCache ..> NpcId : npc_id
```

## 6. 좌표 데이터의 이중 표현

플레이어와 NPC 위치는 타일 좌표와 월드 좌표로 동시에 표현된다.

```mermaid
flowchart LR
    Tile["TilePosition\n(x, y), Y+ 아래"] --> Convert["x * 28 + 14\n(height - y - 1) * 32 + 16"]
    Convert --> World["Transform.translation\nY+ 위"]
    World --> Reverse["world_to_tile"]
    Reverse --> Tile
```

이 구조의 불변 조건은 다음과 같다.

- `TilePosition`은 현재 `MapData` 범위 안이어야 한다.
- 플레이어 Transform 중심이 차지하는 타일과 `TilePosition`이 일치해야 한다.
- 맵 높이가 달라지면 Y 변환 결과도 달라진다.
- 맵 전환 시 Transform과 TilePosition을 반드시 함께 갱신해야 한다.

## 7. 데이터 수명

```mermaid
stateDiagram-v2
    [*] --> AppBuild
    AppBuild --> Startup
    Startup --> MapSession
    MapSession --> MapSession: 이동·이벤트·UI
    MapSession --> TransitionRequested: MapTransition.schedule
    TransitionRequested --> TransitionRequested: 처리기 미등록, 요청 유지
    MapSession --> SaveRequested: F5
    SaveRequested --> MapSession
    MapSession --> LoadRequested: F6
    LoadRequested --> TransitionRequested
```

현재 맵 전환 처리기가 등록되지 않았기 때문에 실제 수명 모델은 전환 요청에서 새 맵 세션으로 넘어가지 않는다. 의도된 모델은 11번 문서에서 별도로 설명한다.

## 8. 변경 감지 사용 지점

Bevy 변경 감지를 사용하는 주요 Query/Resource는 다음과 같다.

| 대상 | 조건 | 최적화/의미 |
|---|---|---|
| `MapData` | `Res::is_changed()` | 전체 타일 Sprite, `ProcessMap`, NPC LOS, 그림자 갱신 |
| 플레이어 `TilePosition` | `Ref::is_changed()` | `process_map_visibility_system`의 15×15 타일 마스크 재계산 |
| `PlayerParameter` | `Changed<PlayerParameter>` | 상태 UI 갱신 |
| `Interaction` | `Changed<Interaction>` | 버튼 눌림/호버 처리 |
| 플레이어 `Transform` | `Ref<Transform>::is_changed()` | 모든 NPC LOS와 가시 캐스터 그림자 정점 재계산 |
| NPC `Transform` | `Ref<Transform>::is_changed()` | 플레이어·맵이 그대로일 때 해당 NPC LOS만 재계산 |
| 캐스터 타일 `Transform`/`Visibility` | `Ref::is_changed()` | 캐스터 위치 또는 `ProcessMap` 경계 이동을 그림자에 반영 |

주의할 점은 `MapData`의 작은 필드 하나만 바뀌어도 Resource 전체가 변경된 것으로 보인다는 것이다. 문 하나가 열려도 모든 타일 Sprite를 순회하는 `update_map_tiles_system`이 실행된다.

`Changed<TilePosition>` 필터는 미등록 `check_portal_system`에는 존재하지만, 등록된 `player_collision_system`에는 없다. 충돌 후처리 시스템은 매 Update 실행되어 `Transform` 중심 타일을 검사하되, 계산한 좌표가 기존 값과 다를 때만 `TilePosition`을 쓴다. `ProcessMap`, NPC LOS, 그림자도 `Visibility`나 ray 수가 실제로 바뀔 때만 해당 상태를 쓴다.

`player_input_system`도 후보 이동이 충돌로 완전히 막혀 최종 위치가 기존 위치와 같으면 `Transform`을 다시 대입하지 않는다. 따라서 벽을 계속 누르는 입력은 플레이어 `Transform`의 변경 감지를 불필요하게 발생시키지 않는다.

## 9. 일반 Rust class와의 대응

Rust에는 전통적인 의미의 class가 없다. 이 프로젝트에서 class와 유사한 책임은 다음처럼 분해되어 있다.

| 객체지향 개념 | 현재 코드 대응 |
|---|---|
| 데이터 클래스 | Component 또는 Resource struct |
| 인터페이스/추상 클래스 | `MapScript` trait |
| 구체 클래스 | `Map01Script`, `Map02Script`, `Map03Script` |
| 싱글턴 서비스 상태 | Bevy Resource |
| 객체 메서드 업데이트 | Query를 받는 System 함수 |
| 메시지 큐 | `UiActionQueue`, `InventoryActionQueue` |
| 씬 객체 | 여러 Component를 묶은 Entity |

```mermaid
flowchart LR
    OOP["전통적 GameObject"] --> Split["ECS 분해"]
    Split --> Data["Component 데이터"]
    Split --> Identity["Entity ID"]
    Split --> Behavior["System 함수"]
    Split --> Shared["Resource 전역 상태"]
```

## 10. 새 데이터 타입을 추가할 때

1. 개별 Entity의 속성인지 World 단일 상태인지 먼저 결정한다.
2. Component라면 어떤 Entity archetype에 붙는지 문서화한다.
3. Resource라면 생성 시점과 제거 시점을 정한다.
4. 읽는 시스템과 쓰는 시스템을 [13 시스템 의존성](13-system-dependency-map.md)에 추가한다.
5. `TilePosition`처럼 여러 종류 Entity가 공유한다면 Query 필터를 명시한다.
6. 저장 대상이라면 ECS 런타임 타입과 직렬화용 DTO의 변환 위치를 정한다.
7. `Commands`로 구조를 바꿀 때 다음 시스템이 같은 프레임에 결과를 요구하는지 확인한다.
