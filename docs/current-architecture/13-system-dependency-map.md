# 시스템 의존성과 데이터 흐름

## 1. 목적

이 문서는 시스템이 어떤 Component와 Resource를 읽고 쓰는지 한곳에 모은다. 기능을 수정했을 때 어떤 후속 시스템이 영향을 받는지, 어떤 실행 순서가 필요한지 찾기 위한 지도다.

## 2. 최상위 의존성 그래프

```mermaid
flowchart TD
    Keyboard["ButtonInput KeyCode"] --> Move["player_input_system"]
    Keyboard --> Trigger["handle_map_triggers_exclusive"]
    Keyboard --> SaveLoad["save/load systems"]
    Keyboard --> InventoryUI["inventory_ui_system"]

    UIButton["input_ui_system"] --> UIQueue["UiActionQueue"]
    UIQueue --> Trigger

    MapData["MapData"] --> Move
    MapData --> Collision["player_collision_system"]
    MapData --> Focus["focus_detection_system"]
    MapData --> ProcessMap["process_map_visibility_system"]
    MapData --> NpcLos["npc_line_of_sight_system"]
    MapData --> Shadow["shadow_casting_system"]
    MapData --> TileSync["update_map_tiles_system"]
    MapData --> Trigger

    Move --> PlayerState["Player Transform / TilePosition / Direction"]
    PlayerState --> Collision
    PlayerState --> Focus
    PlayerState --> Camera["camera_follow_player_system"]
    PlayerState --> ProcessMap
    PlayerState --> NpcLos
    PlayerState --> Shadow
    PlayerState --> SaveLoad

    Focus --> FocusCache["FocusCache"]
    FocusCache --> Trigger
    Trigger --> Script["CurrentMapScript"]
    Script --> EventFlags["EventFlags"]
    Script --> Logs["ConsoleLog / ActionLog"]
    Script --> InventoryQueue["InventoryActionQueue"]
    Script --> Transition["MapTransition"]

    InventoryQueue --> InventorySystem["inventory_system"]
    InventorySystem --> Inventory["Player Inventory"]
    Inventory --> SaveLoad
    Inventory --> InventoryUI

    ProcessMap --> TileVisibility["Map tile Visibility"]
    TileVisibility --> Shadow
    NpcLos --> NpcSight["NpcLineOfSight and NPC Visibility"]
    NpcSight --> NpcSprite["update_npc_sprite_system"]
```

## 3. Component 읽기/쓰기 표

`R`은 읽기, `W`는 쓰기, `S/D`는 Entity 구조 생성/삭제를 뜻한다.

| 시스템 | Player | Npc | Transform | TilePosition | Direction | InputDirection | Inventory | Sprite | Visibility | NpcLineOfSight | FocusTarget |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `player_input_system` | W | 필터 | W | W | W | W | - | - | - | - | - |
| `player_collision_system` | 필터 | - | R | W | - | - | - | - | - | - | - |
| `camera_follow_player_system` | 필터 | - | R/W | - | - | - | - | - | - | - | - |
| `focus_detection_system` | 필터 | 필터 | - | R | R | R | - | - | - | - | S/D |
| `focus_highlight_system` | - | - | - | - | - | - | - | S/D | - | - | R |
| `process_map_visibility_system` | 필터 | 제외 | - | R | - | - | - | - | W | - | - |
| `npc_line_of_sight_system` | 필터 | 필터 | R | - | - | - | - | - | W | W | - |
| `shadow_casting_system` | 필터 | - | R | - | - | - | - | - | R/W | - | - |
| `update_player_sprite_system` | 필터 | - | - | - | - | - | - | W | - | - | - |
| `update_npc_sprite_system` | - | 필터 | - | - | - | - | - | W | - | R | - |
| `inventory_system` | 필터 | - | - | - | - | - | W | - | - | - | - |
| `inventory_ui_system` | 필터 | - | - | - | - | - | R | - | - | - | - |
| `save_game_system` | 필터 | - | - | R | R | - | R | - | - | - | - |
| `restore_loaded_data_system` | 필터 | - | - | - | W | - | W | - | - | - | - |

`player_input_system`은 현재 `Player` 필드를 바꾸지 않지만 Query 시그니처가 `&mut Player`이므로 스케줄러 접근 관점에서는 `W`다. `process_map_visibility_system`의 `Visibility W`는 `(With<MapEntity>, Without<Npc>)`인 타일에 한정된다. `shadow_casting_system`은 캐스터 타일의 `Visibility`를 읽고 대응 Shadow Entity의 `Visibility`를 쓴다. `inventory_ui_system`은 UI Node/Text Entity를 생성·삭제하지만 `Sprite` Component는 만들지 않는다.

### Query 필터 관계

```mermaid
flowchart LR
    TilePosition --> PlayerQuery["With Player"]
    TilePosition --> NpcQuery["With Npc"]
    TilePosition --> MapTileQuery["With MapEntity + Without Npc"]
    Transform --> NpcLosQuery["With Npc + Without Player"]
    Transform --> MainCameraQuery["With MainCamera"]
    Transform --> PlayerTransformQuery["With Player, Without MainCamera"]
```

공용 Component를 Query할 때 필터가 빠지면 타일, NPC, 플레이어가 함께 잡힐 수 있다.

## 4. Resource 읽기/쓰기 표

| 시스템 | MapData | CurrentMapScript | EventFlags | TimeEvents | FocusCache | UI Queue | Inventory Queue | Logs | MapTransition |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `setup_initial_map_exclusive` | W | W | - | 간접 W | - | - | - | W | - |
| `setup_map_system` | R | - | - | - | - | - | - | - | - |
| `player_input_system` | R | - | - | - | - | - | - | - | - |
| `focus_detection_system` | R | - | - | - | W | - | - | - | - |
| `handle_map_triggers_exclusive` | R/W | R/W | 간접 R/W | W | R | W-drain | 간접 W | 간접 W | 간접 W |
| `inventory_system` | - | - | - | - | - | - | W-drain | - | - |
| `update_map_tiles_system` | R | - | - | - | - | - | - | - | - |
| `process_map_visibility_system` | R | - | - | - | - | - | - | - | - |
| `npc_line_of_sight_system` | R | - | - | - | - | - | - | - | - |
| `shadow_casting_system` | R | - | - | - | - | - | - | - | - |
| `save_game_system` | R | - | R | - | - | - | - | - | - |
| `load_game_system` | - | - | W | - | - | - | - | - | W |
| `console_update_system` | - | - | - | - | - | - | - | R | - |
| `input_ui_system` | - | - | - | - | - | W | - | - | - |

`간접`은 exclusive system이 `MapScript`를 호출한 뒤, 맵별 구현이 `World`에서 해당 Resource를 가져가는 경우다.

## 5. 플레이어 이동 파이프라인

```mermaid
sequenceDiagram
    participant K as Keyboard
    participant M as player_input_system
    participant Map as MapData
    participant N as NPC TilePosition
    participant P as Player
    participant C as player_collision_system
    participant F as focus_detection_system
    participant PM as process_map_visibility_system
    participant LOS as npc_line_of_sight_system
    participant NS as update_npc_sprite_system
    participant SH as shadow_casting_system
    participant Cam as camera_follow_player_system

    K->>M: Arrow pressed 상태
    M->>Map: 이동 가능 타일 조회
    M->>N: 점유 타일 집합 구성
    M->>P: Transform/TilePosition/Direction 갱신
    Note over C,SH: ordered Update chain
    P->>C: 현재 Transform과 TilePosition 조회
    C->>Map: Transform 중심 타일의 이동 가능 여부 검사
    C->>PM: 실제 타일 변경만 전달
    PM->>Map: 15×15 ProcessMap 전파
    PM->>PM: 맵 타일 Visibility 갱신
    PM->>LOS: 체인 순서
    P->>LOS: Transform
    LOS->>Map: NPC별 Bresenham 3-ray
    LOS->>NS: rays_reached 및 NPC Visibility
    NS->>SH: NPC 밝기 반영 후 체인 진행
    PM->>SH: 캐스터 타일 Visibility
    P-->>F: 별도 Update 그룹에서 위치·입력 방향·방향 조회
    F-->>Map: 전방 이벤트/문 조회
    P-->>Cam: 별도 Update 그룹에서 Transform 조회
```

`C → PM → LOS → NS → SH` 구간은 Update에서 `.chain()`으로 명시되어 있다. 카메라 추적은 별도 Update 등록이므로 이 체인과 상대 순서는 지정되지 않는다.

### 이동 불변 조건

- 이동 후보 사각형의 네 모서리가 모두 `is_moveable_tile`인 타일에 있어야 한다.
- NPC가 점유한 타일로 이동할 수 없다.
- `Transform`과 `TilePosition`이 같은 위치를 나타내야 한다.
- Direction은 실제 이동 결과, InputDirection은 최근 방향키 의도를 나타낸다.

## 6. 상호작용 파이프라인

```mermaid
sequenceDiagram
    participant P as Player Components
    participant F as focus_detection_system
    participant FC as FocusCache
    participant I as Keyboard/UI Queue
    participant T as handle_map_triggers_exclusive
    participant S as CurrentMapScript
    participant Q as Domain Queues/Flags/Logs

    P->>F: TilePosition, InputDirection, Direction
    F->>FC: type, event_id, npc_id
    I->>T: A/R/S/W 또는 버튼
    T->>FC: 현재 후보 조회
    alt 이벤트 대상
        T->>S: on_event(type, id)
    else NPC 대상
        T->>S: on_talk(npc_id, "hello")
    else 이벤트 없는 문
        T->>T: tile_id XOR 1
    end
    S->>Q: 로그/플래그/아이템/전환 변경
```

### Focus 우선순위

```mermaid
flowchart TD
    Tile["전방 타일"] --> NPC{"NPC 존재?"}
    NPC -->|Yes| Talk["Talk"]
    NPC -->|No| Door{"타일 ID 36..43?"}
    Door -->|Yes| Open["Open"]
    Door -->|No| Search{"Search 이벤트?"}
    Search -->|Yes| S["Search"]
    Search -->|No| Read{"Read 이벤트?"}
    Read -->|Yes| L["Look"]
    Read -->|No| Action{"Action 이벤트?"}
    Action -->|Yes| A["Action"]
    Action -->|No| None["None"]
```

## 7. MapData 변경의 파급 효과

```mermaid
flowchart LR
    Script["MapScript 또는 문 자동 토글"] --> Mutate["MapData.set_tile"]
    Mutate --> Changed["MapData changed"]
    Changed --> TileSync["update_map_tiles_system\nSprite rect/color"]
    Changed --> ProcessMap["process_map_visibility_system\n15×15 타일 마스크 재계산"]
    Changed --> NpcLos["npc_line_of_sight_system\nNPC 3-ray 재계산"]
    Changed --> Shadow["shadow_casting_system\n그림자 재계산"]

    Script --> Immediate["set_tile_and_update_sprite"]
    Immediate --> OneTile["특정 맵 타일 Sprite 즉시 교체\ncasts_shadow로 ShadowCaster 추가/제거"]
```

타일 변경 API가 두 가지다.

- `MapData::set_tile`: 데이터만 변경하고 일반 Update 시스템이 화면을 동기화한다.
- `MapData::set_tile_and_update_sprite`: exclusive World 접근 중 특정 Sprite와 `ShadowCaster`까지 즉시 갱신한다.

두 경로 모두 맵 타일 쿼리에서 NPC를 제외한다. 다만 `set_tile`만 사용하면 광역 시스템은 Sprite만 갱신하고 `ShadowCaster` 구조는 바꾸지 않으므로, 차폐성이 달라지는 문 변경은 `set_tile_and_update_sprite`를 사용해야 한다.

## 8. 렌더링 데이터 흐름

```mermaid
flowchart TD
    BMP["tiles1bit.bmp"] --> Decoder["bmp_loader"]
    Decoder --> Image["Assets Image"]
    Image --> TileSheet["TileSheet Resource"]

    MapData --> TileRenderer["render_map_tiles"]
    TileSheet --> TileRenderer
    ScreenColor["ScreenColorMask"] --> TileRenderer
    TileRenderer --> TileEntity["Tile Sprite Entities"]

    TileSheet --> PlayerSprite["update_player_sprite_system"]
    TileSheet --> NpcSprite["update_npc_sprite_system"]
    NpcSight["NpcLineOfSight rays_reached"] --> NpcSprite
    PlayerSprite --> PlayerEntity["Player Sprite"]
    NpcSprite --> NpcEntity["NPC Sprite"]
```

```mermaid
flowchart LR
    PlayerTransform --> ShadowSystem["shadow_casting_system"]
    CasterTransform["ShadowCaster Transform"] --> ShadowSystem
    CasterVisibility["Visible ShadowCaster"] --> ShadowSystem
    ShadowSystem --> MeshAssets["Assets Mesh"]
    ShadowSystem --> MaterialAssets["Assets ColorMaterial"]
    MeshAssets --> ShadowEntity
    MaterialAssets --> ShadowEntity
```

그림자 Entity와 Mesh handle은 캐스터별로 보관해 재사용한다. 플레이어가 움직일 때 기존 Mesh의 position attribute를 갱신하며, `ProcessMap` 밖의 숨은 캐스터는 형상 계산을 건너뛴다.

## 9. 로그 데이터 흐름

```mermaid
flowchart LR
    MapScript --> ConsoleLog
    MapScript --> ActionLog
    SaveLoad --> Terminal["stderr 로그"]
    InventorySystem --> Terminal

    ConsoleLog --> ConsoleUpdate["console_update_system"]
    ActionLog --> ActionUpdate["action_log_update_system"]
    ConsoleUpdate --> ConsoleRows["우측 Text Entity rows"]
    ActionUpdate --> ActionRows["좌측 Text Entity rows"]
    ConsoleRows --> Scroll["수동/자동 스크롤"]
    ActionRows --> Scroll
```

게임 내 사용자 메시지와 개발 로그가 분리되어 있지 않다. 일부 시스템은 `ConsoleLog`, 일부는 `ActionLog`, 일부는 `println!/eprintln!`을 사용한다.

## 10. 저장/로드 의존성

```mermaid
flowchart TD
    F5 --> SaveSystem["save_game_system"]
    PlayerData["TilePosition, Direction, Inventory"] --> SaveSystem
    MapData --> SaveSystem
    EventFlags --> SaveSystem
    SaveSystem --> Json["savegame.json"]

    F6 --> LoadSystem["load_game_system"]
    Json --> LoadSystem
    LoadSystem --> EventFlags
    LoadSystem --> Transition["MapTransition.schedule"]
    LoadSystem --> Loaded["LoadedGameData"]
    Loaded --> Restore["restore_loaded_data_system"]
    Restore --> PlayerInventory["Inventory + Direction"]
```

현재 `MapTransition` 처리기가 등록되지 않아 로드의 맵/위치 복원 체인은 중간에서 끊긴다. `LoadedGameData`는 현재 존재하는 플레이어에 빠르게 적용될 수 있어, 새 맵 스폰 완료를 보장하는 순서도 필요하다.

## 11. 순서 민감 구간

| 생산자 | 소비자 | 필요한 의미 | 현재 명시 여부 |
|---|---|---|---|
| `focus_detection_system` | `focus_highlight_system` | 최신 포커스를 표시 | 명시 안 됨; 검증 필요 |
| `input_ui_system` | PreUpdate 트리거 | 버튼을 다음 트리거 시점에 소비 | 스케줄 경계로 다음 프레임 |
| `MapScript` | `inventory_system` | PreUpdate에서 만든 획득 큐를 Inventory에 반영 | PreUpdate → Update 순서로 같은 메인 루프에서 소비 |
| `player_collision_system` | `process_map_visibility_system` | 확정된 타일 좌표로 마스크 계산 | `.chain()`으로 명시 |
| `GamePlugin`의 시야·표현 체인 | ProcessMap → NPC LOS → NPC sprite → 그림자 | 타일 마스크, NPC 가시성·밝기, 가시 캐스터 그림자 순서 | `.chain()`으로 명시 |
| `MapData` 변경 | `update_map_tiles_system`과 시야·그림자 체인 | Sprite와 시야 표현을 같은 데이터로 갱신 | 두 Update 등록 그룹 사이 순서 미지정 |
| `load_game_system` | 맵 전환 처리 | 새 맵 생성 | 처리기 미등록 |
| 맵 전환 처리 | `restore_loaded_data_system` | 새 플레이어/보존 플레이어에 복원 | 처리 순서 미정 |
| UI 레이아웃 | `update_camera_viewport` | 계산된 UI 사각형 사용 | Startup → PostUpdate로 분리 |

## 12. 제안되는 SystemSet 경계

아래는 현재 구현 설명이 아니라, 의존성을 명시적으로 만들 때 사용할 수 있는 제안이다.

```mermaid
flowchart LR
    InputSet["Input"] --> MovementSet["Movement"]
    MovementSet --> TriggerSet["Trigger"]
    TriggerSet --> DomainSet["DomainMutation"]
    DomainSet --> DetectionSet["Detection"]
    DetectionSet --> RenderSyncSet["RenderSync"]
    RenderSyncSet --> UiSet["UI"]
    UiSet --> ViewportSet["Viewport"]
```

| 제안 Set | 포함 후보 |
|---|---|
| `Input` | UI interaction 수집, 키보드 의도 수집 |
| `Movement` | 이동, 충돌 확정, 타일 좌표 동기화 |
| `Trigger` | On/Time/Action/Search/Look/Talk 디스패치 |
| `DomainMutation` | 인벤토리 큐, 맵 전환, 로드 복원 |
| `Detection` | 포커스, 시야, 그림자 입력 계산 |
| `RenderSync` | 타일/캐릭터/하이라이트/그림자 표현 갱신 |
| `UI` | 로그, 상태, 인벤토리 표시 |
| `Viewport` | UI 레이아웃 기반 카메라 viewport |

## 13. 변경 영향 분석 절차

기능을 수정할 때 다음 순서로 확인한다.

1. 변경되는 Component 또는 Resource를 찾는다.
2. 이 문서 표에서 해당 데이터를 읽는 시스템을 모두 찾는다.
3. 생산자와 소비자가 같은 스케줄인지 확인한다.
4. 같은 프레임 반영이 필요한지, 다음 프레임이어도 되는지 결정한다.
5. `Commands` 또는 exclusive World 변경인지 확인한다.
6. MapData처럼 변경 감지가 넓게 퍼지는 Resource인지 확인한다.
7. 최소 한 개의 입력→도메인→표현 통합 테스트 시나리오를 만든다.
