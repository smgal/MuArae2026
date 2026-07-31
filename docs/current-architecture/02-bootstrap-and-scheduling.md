# 부트스트랩과 시스템 스케줄

## 1. 애플리케이션 진입점

`src/main.rs`는 세 가지 일을 한다.

1. `App::new()`로 Bevy 애플리케이션을 만든다.
2. `DefaultPlugins`의 창, 이미지 샘플링, 에셋 메타 검사를 설정한다.
3. 프로젝트의 `GamePlugin`을 추가하고 `run()`을 호출한다.

```mermaid
flowchart TD
    Main["fn main"] --> App["App::new"]
    App --> Defaults["DefaultPlugins"]
    Defaults --> Window["WindowPlugin\n800 x 600, AVEJ Game"]
    Defaults --> Image["ImagePlugin::default_nearest\n픽셀 이미지 최근접 샘플링"]
    Defaults --> Asset["AssetPlugin\n.meta 검사 비활성"]
    App --> Game["GamePlugin"]
    Game --> Run["App::run"]
```

최근접 샘플링은 저해상도 BMP 타일을 확대했을 때 흐려지는 것을 막는다. `AssetMetaCheck::Never`는 `.meta` 파일이 없는 현재 자산 구성을 허용한다.

## 2. Composition Root: `GamePlugin`

`core::GamePlugin`은 현재 프로젝트의 composition root다. 타입을 정의하는 곳은 여러 모듈에 흩어져 있지만, 실제 실행 여부는 대부분 이 플러그인의 `build`에서 결정된다.

```mermaid
flowchart LR
    GamePlugin --> Insert["Resource 삽입"]
    GamePlugin --> Startup["Startup 시스템 등록"]
    GamePlugin --> Pre["PreUpdate 시스템 등록"]
    GamePlugin --> Fixed["FixedUpdate 시스템 등록"]
    GamePlugin --> Update["Update 시스템 등록"]
    GamePlugin --> Post["PostUpdate 시스템 등록"]
```

### 초기 삽입 리소스

| Resource | 초기값 | 목적 |
|---|---|---|
| `ScreenColorMask` | `DEFAULT_THEME` 기반 팔레트 | 타일·캐릭터 틴트와 UI 색상 |
| `EventFlags` | 빈 HashMap | 맵 이벤트 진행 플래그 |
| `ActiveEvents` | 빈 목록 | 이전 이벤트 구조의 보존 타입; 현재 소비자 없음 |
| `TimeEvents` | tick 0, 빈 큐 | 지연형 맵 이벤트 |
| `ItemRegistry` | 빈 레지스트리 | Startup에서 기본 아이템 등록 |
| `Time<Fixed>` | 60Hz | FixedUpdate 간격 |
| `MapTransition` | 예약 없음 | 목표 맵과 좌표 보관 |
| `FocusCache` | 타겟 없음 | 상호작용 후보 캐시 |
| `CurrentMapScript` | `EmptyMapScript` | Startup에서 Map01로 교체 |
| `InventoryActionQueue` | 빈 큐 | 아이템 변경 명령 |
| `UiActionQueue` | 빈 큐 | 버튼 클릭 명령 |
| `ConsoleLog` | 빈 로그 | 우측 이벤트/대화 콘솔 |
| `ActionLog` | 빈 로그 | 좌측 상단 독백/도움말 로그 |

리소스 삽입 호출이 소스상 시스템 등록 뒤에 있어도 모두 `Plugin::build` 중 앱에 구성된다. 실제 Startup 스케줄이 실행되는 시점에는 이 리소스들이 World에 존재한다.

## 3. Startup 체인

Startup에서 등록된 다섯 시스템은 `.chain()`으로 명시적 순서를 갖는다.

```mermaid
sequenceDiagram
    participant App as Bevy App
    participant Tile as load_tile_sheet
    participant Items as load_item_registry_system
    participant UI as setup_ui_layout_system
    participant Map as setup_initial_map_exclusive
    participant Render as setup_map_system

    App->>Tile: tiles1bit.bmp 디코딩 및 TileSheet 삽입
    Tile->>Items: 기본 아이템 이름/설명 등록
    Items->>UI: UI 카메라와 2열 레이아웃 생성
    UI->>Map: 빈 MapData 삽입, Map01Script.on_load
    Map->>Render: 카메라, 타일, 플레이어, NPC 스폰
```

```mermaid
flowchart LR
    A["1. TileSheet"] --> B["2. ItemRegistry"]
    B --> C["3. UI Layout"]
    C --> D["4. Map01 Data"]
    D --> E["5. Map Render"]

    A -. 제공 .-> E
    C -. MapViewMarker .-> CameraViewport["PostUpdate Viewport"]
    D -. MapData .-> E
```

### Startup 결과 Entity

- UI 전용 `Camera2d` 1개
- 전체 화면 Root Node와 로그, 맵 뷰, 상태, 버튼 하위 Node들
- `MainCamera`가 부착된 맵 카메라 1개
- 맵의 모든 타일에 해당하는 Sprite Entity
- 플레이어 Entity 1개
- `MapData.npcs`에 정의된 NPC Entity들

## 4. 프레임 스케줄 구조

현재 코드가 사용하는 주요 스케줄은 다음과 같다.

```mermaid
flowchart LR
    First["입력/엔진 전처리"] --> PreUpdate
    PreUpdate["PreUpdate\n맵 트리거"] --> FixedUpdate["FixedUpdate 0..N회\n플레이어 이동"]
    FixedUpdate --> Update["Update\n게임·표시·UI"]
    Update --> PostUpdate["PostUpdate\n카메라 Viewport"]
    PostUpdate --> Render["Bevy Render"]
```

FixedUpdate는 렌더 프레임마다 정확히 한 번이라고 가정하면 안 된다. 누적 시간에 따라 한 번도 실행되지 않거나 여러 번 실행될 수 있다. 프로젝트는 60Hz `Time<Fixed>`와 상수 `FIXED_TIMESTEP = 1/60`을 함께 사용한다.

## 5. PreUpdate

| 시스템 | 입력 | 출력/부작용 |
|---|---|---|
| `handle_map_triggers_exclusive` | 키보드, `UiActionQueue`, `Player.TilePosition`, `FocusCache`, `MapData`, `TimeEvents` | `MapScript::on_event/on_talk` 호출, 문 토글, 로그·플래그·인벤토리 큐 변경 |

이 함수는 `&mut World`를 직접 받는 exclusive system이다. 내부 처리 순서는 다음과 같다.

```mermaid
flowchart TD
    Start["PreUpdate 시작"] --> On["플레이어 타일 변경 검사\nOn 이벤트 수집"]
    On --> UIQ["UiActionQueue drain"]
    UIQ --> Key["키보드 + FocusCache로\nAction/Search/Read/Open/Talk 결정"]
    Key --> Door["이벤트 없는 일반 문이면\n타일 ID XOR 1"]
    Door --> Time["TimeEvents tick 갱신·만료 수집"]
    Time --> Dispatch["CurrentMapScript에 디스패치"]
```

PreUpdate가 이동 FixedUpdate보다 먼저이므로, On 이벤트는 보통 직전 FixedUpdate에서 바뀐 `TilePosition`을 다음 프레임의 PreUpdate에서 관찰한다. UI 버튼은 Update에서 큐에 들어가고 다음 PreUpdate에서 소비되는 구조다.

## 6. FixedUpdate

| 시스템 | 입력 | 출력 |
|---|---|---|
| `player_input_system` | 방향키, `MapData`, NPC 위치 | 플레이어 `Transform`, `TilePosition`, `Direction`, `InputDirection` |

```mermaid
flowchart LR
    Keys["Arrow Keys"] --> Vector["raw_input / move_direction"]
    Vector --> Step["120 px/s x 1/60"]
    Step --> XTest["X축 충돌 검사"]
    XTest --> YTest["Y축 충돌 검사"]
    YTest --> Transform["Transform 적용"]
    Transform --> Direction["Direction 갱신"]
    Transform --> TilePosition["world_to_tile"]
```

이동 함수 자체가 플레이어 사각형의 네 모서리와 NPC 점유 타일을 사전 검사한다. 충돌로 최종 X/Y가 기존 위치와 같으면 `Transform`을 다시 쓰지 않고 반환하므로, 벽을 미는 입력만으로 NPC LOS나 그림자의 `Changed<Transform>` 경로가 실행되지는 않는다. Update의 `player_collision_system`은 `Transform` 중심 타일이 이동 가능한 경우 좌표가 달라졌을 때만 `TilePosition`을 동기화하며, `Transform`을 되돌리거나 NPC 충돌을 다시 검사하지 않는다.

## 7. Update 시스템 그룹

### 게임 데이터·표시 그룹

`GamePlugin`의 첫 번째 Update 튜플:

| 시스템 | 주 책임 |
|---|---|
| `inventory_system` | `InventoryActionQueue`를 플레이어 Inventory에 적용 |
| `inventory_ui_system` | I 키로 인벤토리 오버레이 토글 |
| `restore_loaded_data_system` | 일회성 `LoadedGameData`를 플레이어에 적용 |
| `save_game_system` | F5로 JSON 저장 |
| `load_game_system` | F6로 JSON 읽기 및 맵 전환 예약 |
| `tile_animation_system` | 21~26 타일 rect 순환 |
| `focus_detection_system` | 플레이어 전방 상호작용 후보 계산 |
| `focus_highlight_system` | 포커스 테두리 Sprite 생성 |
| `update_map_tiles_system` | 변경된 `MapData`를 Sprite rect에 반영 |

### 시야·NPC·그림자 순서 체인

다음 다섯 시스템은 별도의 Update 튜플에서 `.chain()`으로 연결된다. 이 순서는 같은 프레임 안에서 게임 의미상의 계약으로 보장된다.

```mermaid
flowchart LR
    Collision["player_collision_system"] --> ProcessMap["process_map_visibility_system"]
    ProcessMap --> NpcLos["npc_line_of_sight_system"]
    NpcLos --> NpcSprite["update_npc_sprite_system"]
    NpcSprite --> Shadow["shadow_casting_system"]
```

| 시스템 | 주 책임 |
|---|---|
| `player_collision_system` | 플레이어 중심 타일 검사 후, 좌표가 실제로 달라질 때만 `TilePosition` 동기화 |
| `process_map_visibility_system` | 플레이어 주변 15×15 원작식 `ProcessMap`을 계산해 맵 타일만 숨김/표시 |
| `npc_line_of_sight_system` | NPC별 중심·양측 Bresenham 3-ray를 계산하고 `NpcLineOfSight`와 가시성 갱신 |
| `update_npc_sprite_system` | NPC 애니메이션 rect와 도달 ray 수별 0/1/2/3단계 밝기 갱신 |
| `shadow_casting_system` | 현재 `ProcessMap` 안의 가시 캐스터만 그림자 형상을 갱신하고 기존 메시 재사용 |

`process_map_visibility_system`은 `TilePosition` 또는 `MapData`가 바뀔 때만 계산한다. 이동과 충돌 시스템은 실제 위치가 달라질 때만 `Transform`/`TilePosition`을 쓰고, 시야·LOS·그림자 시스템도 기존 값과 다를 때만 `Visibility`나 `rays_reached`를 쓰므로 변경 감지가 불필요하게 다음 프레임으로 전파되는 범위를 줄인다.

### 플레이어 표현 시스템

| 시스템 | 주 책임 |
|---|---|
| `update_player_sprite_system` | 시간 기반 플레이어 프레임 선택 |

### 로그 UI 그룹

| 시스템 | 주 책임 |
|---|---|
| `console_update_system` | ConsoleLog 변경분을 UI Entity로 추가 |
| `test_log_system` | 디버그 키 기반 테스트 메시지 |
| `console_scroll_system` | 마우스 휠 스크롤 |
| `console_auto_scroll_system` | 새 메시지 시 아래로 이동 |
| `action_log_update_system` | ActionLog 변경분 렌더 |
| `action_log_scroll_system` | ActionLog 수동 스크롤 |
| `action_log_auto_scroll_system` | ActionLog 자동 스크롤 |

### 상태·버튼·종료 그룹

| 시스템 | 주 책임 |
|---|---|
| `status_update_system` | PlayerParameter 변경 시 HP/MP/이름 표시 |
| `input_ui_system` | 버튼 Interaction을 `UiActionQueue`에 추가 |
| `handle_esc_exit` | ESC 시 프로세스 종료 |

### 별도 Update 시스템

`camera_follow_player_system`은 메인 카메라의 X/Y를 플레이어 Transform에 즉시 맞춘다.

## 8. PostUpdate

| 시스템 | 입력 | 출력 |
|---|---|---|
| `update_camera_viewport` | Window, `MapViewMarker`의 계산된 UI 크기/위치 | `MainCamera.viewport` |

UI 레이아웃 계산 결과를 사용해야 하므로 PostUpdate에 놓여 있다.

```mermaid
flowchart LR
    UILayout["ComputedNode + UiGlobalTransform"] --> Rect["물리 픽셀 사각형"]
    Window["Window Physical Size"] --> Clamp["경계 Clamp"]
    Rect --> Clamp
    Clamp --> Viewport["MainCamera.viewport"]
```

## 9. 명시적 순서와 비명시적 순서

현재 명시적 순서가 있는 곳은 두 군데다.

- Startup의 다섯 시스템은 하나의 `.chain()`으로 연결된다.
- Update의 `player_collision_system → process_map_visibility_system → npc_line_of_sight_system → update_npc_sprite_system → shadow_casting_system`도 별도 `.chain()`으로 연결된다.

따라서 같은 프레임에 플레이어 타일 좌표를 확정한 뒤 타일 표시 영역을 만들고, NPC LOS와 밝기를 적용한 다음, 가시 캐스터를 기준으로 그림자를 갱신하는 순서는 보장된다. 반면 다른 Update 튜플과 이 체인 사이에는 `.before()`나 `.after()`가 없다.

따라서 다음 관계는 코드상 명시적으로 보장되지 않는다.

- `focus_detection_system`이 만든 `FocusTarget`을 같은 Update의 `focus_highlight_system`이 즉시 볼지 여부
- 문 변경 뒤 별도 그룹의 `update_map_tiles_system`과 시야·NPC·그림자 체인 중 어느 쪽이 먼저 실행되는지
- 로드 예약과 복원 시스템 사이의 정밀한 프레임 경계
- `inventory_system`이 큐를 적용한 뒤 같은 Update의 `inventory_ui_system`이 최신 Inventory를 읽는지

Bevy가 데이터 접근 충돌과 deferred command 적용 지점에 따라 안전하게 스케줄하지만, 위와 같은 **게임 의미상의 순서**는 별도 SystemSet 또는 명시적 ordering을 추가해 검증해야 한다.

```mermaid
flowchart TD
    Ordered["현재 명시 체인"] --> Collision["Collision"]
    Collision --> ProcessMap["ProcessMap"]
    ProcessMap --> NpcLos["NPC LOS"]
    NpcLos --> NpcSprite["NPC Sprite"]
    NpcSprite --> Shadow["Shadow"]
    Other["그 밖의 Update 그룹"] -. 순서 미지정 .-> Ordered
    Improved["권장: SystemSet"] --> Detect["Detect"]
    Detect --> Apply["Apply"]
    Apply --> RenderSync["RenderSync"]
    RenderSync --> UI["UI"]
```

## 10. 존재하지만 등록되지 않은 시스템

| 함수/모듈 | 상태 | 영향 |
|---|---|---|
| `map_transition_system` | 미등록 | `MapTransition::schedule` 호출이 실제 전환으로 이어지지 않음 |
| `check_portal_system` | 미등록 | 별도 포탈 검사 방식은 실행되지 않음 |
| `load_map_system` | 빈 골격, 미등록 | AssetServer 기반 맵 로딩 없음 |
| `load_object_sheet` | 미등록 | `object.bmp` 별도 시트가 현재 렌더러에 공급되지 않음 |
| `setup_original_image_test` 및 표시 시스템 | 미등록 | 디버그용 원본 전체 이미지 표시 없음 |
| `DialogueState` 관련 UI/입력 | 모듈 미등록 | 자유 입력 대화 UI 없음 |
| `GameState` | `init_state` 없음 | 상태별 `run_if(in_state(...))` 제어 없음 |

```mermaid
flowchart LR
    ScheduleRequest["MapTransition.schedule"] -.->|처리 시스템 미등록| NoTransition["target_map_id가 남음"]
    StateEnum["GameState enum"] -.->|App.init_state 없음| NoStateGate["모든 등록 시스템이 상태와 무관하게 실행"]
    DialogueFiles["DialogueState / ui::dialogue"] -.->|mod 및 system 등록 없음| NoTextInput["현재 on_talk는 고정 hello 중심"]
```

## 11. 스케줄을 수정할 때 확인할 항목

1. 새 시스템이 읽고 쓰는 Component/Resource를 표로 작성한다.
2. 같은 프레임에 결과가 필요한 소비자가 있는지 확인한다.
3. 필요한 경우 `SystemSet`과 `.before/.after` 또는 `.chain()`을 사용한다.
4. `Commands`로 생성한 Entity를 다음 시스템이 즉시 Query해야 하는지 확인한다.
5. FixedUpdate와 Update 사이에 놓인 데이터가 여러 번 또는 0번 갱신될 가능성을 확인한다.
6. exclusive system을 추가할 때 병렬 실행을 막는 범위를 최소화한다.
7. 상태 전환을 도입한다면 현재 항상 실행되는 저장, UI, 이동, 포커스 시스템의 실행 조건을 명시한다.
