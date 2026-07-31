# 저장·로드와 맵 전환

> 기준: 현재 `avej-game` Rust/Bevy 코드. “정의된 함수”와 “실제 앱 스케줄에 등록되어
> 실행되는 함수”를 구분한다.

## 1. 현재 상태 요약

저장과 로드는 F5/F6 입력 시스템으로 앱에 등록되어 있으나, **맵 전환 소비 단계가
등록되어 있지 않아 전체 복원은 완성되지 않았다.**

| 기능 | 현재 결과 |
|---|---|
| F5 저장 | 등록되어 실행됨. 현재 작업 디렉터리 기준 `savegame.json`에 JSON 기록 |
| F6 파일 읽기/파싱 | 등록되어 실행됨 |
| F6 이벤트 플래그 복원 | 실행됨 |
| F6 인벤토리/방향 복원 | `LoadedGameData`를 거쳐 현재 플레이어에 적용됨 |
| F6 맵/위치 복원 | `MapTransition`에 요청만 기록됨. 소비 시스템 미등록으로 적용되지 않음 |
| 플레이어 이름/스탯 복원 | TODO; 적용되지 않음 |
| 변경된 맵 타일 복원 | 스키마만 있고 저장·적용되지 않음 |
| 일반 맵 전환 | Map01이 요청은 만들지만 실제 전환 시스템 미등록 |

현재 초기 Map01의 `MapData.map_id`가 설정되지 않아 기본값 `0`인 점도 중요하다.
따라서 일반적인 초기 실행에서 F5를 누르면 화면은 Map01이어도 `map_id: 0`이 저장된다.

## 2. 관련 파일과 역할

| 파일 | 역할 | 실제 연결 상태 |
|---|---|---|
| [`resources/save_data.rs`](../../avej-game/src/resources/save_data.rs#L5-L124) | JSON 저장 스키마, 버전, 방향/아이템 변환 | F5/F6에서 사용 |
| [`systems/save_load_system.rs`](../../avej-game/src/systems/save_load_system.rs#L11-L193) | F5 저장, F6 로드, 일회성 복원 | 세 시스템 모두 `Update`에 등록 |
| [`resources/map_transition.rs`](../../avej-game/src/resources/map_transition.rs#L3-L21) | 목표 맵 ID와 목표 타일 위치를 보관 | 리소스 등록 및 요청 생산됨 |
| [`systems/map_transition.rs`](../../avej-game/src/systems/map_transition.rs#L6-L84) | 전환 요청 소비, 맵 제거/JSON 로드/재렌더/플레이어 이동 | 함수는 있으나 스케줄 미등록 |
| [`systems/map_transition.rs`](../../avej-game/src/systems/map_transition.rs#L86-L132) | On 이벤트 ID 7 기반 테스트 포탈 감지 | 함수는 있으나 스케줄 미등록 |
| [`systems/map_loader.rs`](../../avej-game/src/systems/map_loader.rs#L28-L102) | `assets/maps/mapNN.json` 동기 로드와 구조 검증 | 미등록 전환 시스템에서만 호출 |
| [`maps/mod.rs`](../../avej-game/src/maps/mod.rs#L5-L77) | 코드 기반 `MapScript`, 초기 Map01 로드 | 현재 초기 맵 경로로 사용 |
| [`maps/map01.rs`](../../avej-game/src/maps/map01.rs#L184-L209) | 집 진입 이벤트에서 Map02 전환 예약 | 요청은 발생하지만 소비되지 않음 |
| [`maps/map02.rs`](../../avej-game/src/maps/map02.rs#L92-L152) | 코드 기반 Map02 데이터와 스크립트 | 초기/전환 경로에서 선택되지 않음 |
| [`maps/map03.rs`](../../avej-game/src/maps/map03.rs#L106-L123) | 코드 기반 Map03 이벤트 | Map02 복귀는 TODO 메시지만 존재 |
| [`assets/maps/map02.json`](../../avej-game/assets/maps/map02.json#L1-L5) | JSON 로더가 읽을 수 있는 현재 유일한 `mapNN.json` | `map_id`가 1인 63×25 데이터 |
| [`core/mod.rs`](../../avej-game/src/core/mod.rs#L47-L63) | 저장/로드 시스템의 실제 등록 근거 | 전환 시스템은 이 목록에 없음 |

## 3. 저장 데이터 모델

저장 버전은 `CURRENT_SAVE_VERSION = 1`이다. `SaveData`는 `#[serde(default)]`를 사용하므로
누락 필드는 각 타입의 `Default` 값으로 채워진다
([`save_data.rs:5-37`](../../avej-game/src/resources/save_data.rs#L5-L37)).

```mermaid
classDiagram
    class SaveData {
        +u32 version
        +u32 map_id
        +PlayerSaveData player
        +InventorySaveData inventory
        +EventFlagsSaveData event_flags
        +MapChangesSaveData map_changes
    }
    class PlayerSaveData {
        +String name
        +i32 level
        +i32 hp
        +i32 max_hp
        +i32 mp
        +i32 max_mp
        +i32 xp
        +u32 tile_x
        +u32 tile_y
        +usize direction
    }
    class InventorySaveData {
        +Vec~ItemSaveData~ items
    }
    class ItemSaveData {
        +u32 item_id
        +u32 aux1
        +u32 aux2
    }
    class EventFlagsSaveData {
        +HashMap~i32_bool~ flags
    }
    class MapChangesSaveData {
        +HashMap changed_tiles
    }

    SaveData *-- PlayerSaveData
    SaveData *-- InventorySaveData
    InventorySaveData *-- ItemSaveData
    SaveData *-- EventFlagsSaveData
    SaveData *-- MapChangesSaveData
```

`direction`의 파일 표현은 enum 판별값을 그대로 저장하지 않고 명시적으로 변환한다.

| 저장 숫자 | `Direction` |
|---:|---|
| 0 | `Down` |
| 1 | `Up` |
| 2 | `Left` |
| 3 | `Right` |

변환 코드는 [`PlayerSaveData::direction_from_enum`과
`direction_to_enum`](../../avej-game/src/resources/save_data.rs#L55-L73)에 있다. 알 수 없는
숫자는 로드할 때 `Down`으로 폴백한다.

## 4. F5 저장 흐름

`save_game_system`은 `Update`에 등록되어 있고 F5가 막 눌린 프레임에만 실행된다
([`save_load_system.rs:15-25`](../../avej-game/src/systems/save_load_system.rs#L15-L25)).
플레이어 쿼리의 첫 엔티티에서 위치, 방향, 인벤토리를 읽고 `MapData`, `EventFlags`와 합쳐
`SaveData`를 만든다.

```mermaid
sequenceDiagram
    actor User as 사용자
    participant Save as save_game_system
    participant Player as Player entity
    participant Map as MapData
    participant Flags as EventFlags
    participant DTO as SaveData
    participant File as savegame.json

    User->>Save: F5 just_pressed
    Save->>Player: TilePosition, Direction, Inventory 조회
    Save->>Map: map_id 조회
    Save->>Flags: flags clone
    Save->>DTO: SaveData::default 생성
    Save->>DTO: 조회값과 고정 스탯 기록
    Save->>DTO: serde_json pretty 직렬화
    Save->>File: File::create 후 write_all
```

`SAVE_FILE_PATH`는 절대 경로나 OS별 사용자 데이터 디렉터리가 아니라
`"savegame.json"`이라는 상대 경로다
([`save_load_system.rs:11-13`](../../avej-game/src/systems/save_load_system.rs#L11-L13)). 따라서
실제 파일 위치는 **프로세스를 시작한 현재 작업 디렉터리**에 따라 달라진다.

### 4.1 실제 저장값과 생략값

| 영역 | F5에 기록되는 값 | 근거/제한 |
|---|---|---|
| 버전 | 항상 `1` | `CURRENT_SAVE_VERSION` |
| 맵 ID | `MapData.map_id` | 현재 코드 기반 Map01은 ID를 설정하지 않아 보통 `0` |
| 플레이어 위치 | 실제 `TilePosition.x/y` | 저장됨 |
| 플레이어 방향 | 실제 `Direction`을 0~3으로 변환 | 저장됨 |
| 인벤토리 | 각 아이템의 `item_id`, `aux1`, `aux2` | 저장됨 |
| 이벤트 플래그 | `EventFlags.flags.clone()` | 저장됨 |
| 이름 | 항상 `"Player"` | 실제 `Player.name`을 읽지 않음 |
| 레벨/HP/MP/XP | 각각 1, 100/100, 50/50, 0 | 실제 컴포넌트를 읽지 않는 고정값 |
| 골드/능력치 | 스키마에 필드 없음 | 저장되지 않음 |
| 맵 타일 변경 | 빈 기본 `MapChangesSaveData` | 필드는 있으나 F5에서 채우지 않음 |
| 시간 이벤트 | 스키마에 필드 없음 | 현재 틱과 예약 이벤트 미저장 |
| 포커스/대화/UI | 스키마에 필드 없음 | 미저장 |

저장 시스템의 실제 값 조립은
[`save_load_system.rs:27-63`](../../avej-game/src/systems/save_load_system.rs#L27-L63)에 있다.
`map_changes.changed_tiles` 타입은 선언되어 있지만
([`save_data.rs:118-124`](../../avej-game/src/resources/save_data.rs#L118-L124)), 저장 시스템은
이를 채우지 않아 `SaveData::default()`의 빈 맵이 그대로 기록된다.

### 4.2 초기 `map_id == 0`이 되는 이유

```mermaid
flowchart TD
    Default["MapData::default"] --> Zero["map_id = 0"]
    Initial["Map01Script.on_load"] --> Common["load_map_data_common"]
    Common --> Fields["tiles / events / npcs / width / height 갱신"]
    Fields -.-> Missing["map_id는 갱신하지 않음"]
    Zero --> Save["F5: save_data.map_id = map_data.map_id"]
    Missing --> Save
    Save --> Result["일반 초기 실행의 JSON map_id = 0"]
```

Map02와 Map03의 코드 기반 `on_load`도 `tiles`, `events`, `npcs`, `width`, `height`만
설정하며 `map_id`는 대입하지 않는다
([`map02.rs:134-140`](../../avej-game/src/maps/map02.rs#L134-L140),
[`map03.rs:81-87`](../../avej-game/src/maps/map03.rs#L81-L87)).

## 5. F6 로드의 실제 흐름

F6 로드는 다음 세 종류의 변경을 만든다.

1. `EventFlags`는 로드 시스템 안에서 즉시 덮어쓴다.
2. `MapTransition`에 저장된 맵 ID와 위치를 예약한다.
3. 플레이어 방향/인벤토리를 담은 일회성 `LoadedGameData`를 `Commands`로 삽입한다.

```mermaid
sequenceDiagram
    actor User as 사용자
    participant Load as load_game_system
    participant File as savegame.json
    participant Flags as EventFlags
    participant Transition as MapTransition
    participant Commands as Commands
    participant Pending as LoadedGameData
    participant Restore as restore_loaded_data_system
    participant Player as 현재 Player entity

    User->>Load: F6 just_pressed
    Load->>File: open + read_to_string
    File-->>Load: JSON
    Load->>Load: serde_json from_str SaveData
    Load->>Flags: 저장 flags로 즉시 교체
    Load->>Transition: schedule(map_id, tile position)
    Load->>Commands: LoadedGameData 삽입 예약
    Commands-->>Pending: deferred commands 적용 후 리소스 생성
    Restore->>Pending: 이후 실행 시점에 읽기
    Restore->>Player: Inventory 및 Direction 교체
    Restore->>Commands: LoadedGameData 제거 예약
    Note over Transition: 등록된 소비 시스템이 없어 요청은 남아 있음
```

`Commands` 삽입은 지연 적용된다. 따라서 같은 `Update` 튜플 안의 함수 나열만으로
`load_game_system` 직후 `restore_loaded_data_system`이 새 리소스를 볼 수 있다고 가정하면
안 된다. 지연 명령이 적용된 이후 실행 시점에 복원이 이루어진다. 현재 구조에서는
플레이어 엔티티가 이미 존재하므로 인벤토리와 방향은 복원될 수 있지만, 맵과 위치는
바뀌지 않는다.

### 5.1 버전 처리

- JSON의 버전이 현재 버전보다 높으면 경고만 출력하고 로드는 계속한다
  ([`save_load_system.rs:120-127`](../../avej-game/src/systems/save_load_system.rs#L120-L127)).
- 더 낮은 버전을 위한 명시적 마이그레이션 함수는 없다.
- `#[serde(default)]` 덕분에 누락 필드는 기본값으로 보완된다.
- 파싱 오류, 파일 부재, 읽기 오류는 로그를 출력하고 반환한다.

### 5.2 필드별 복원 현황

| 저장 필드 | F6 적용 대상 | 현재 적용 여부 |
|---|---|---|
| `event_flags.flags` | `EventFlags.flags` | 적용됨 |
| `inventory.items` | 현재 플레이어 `Inventory.items` | 적용됨 |
| `player.direction` | 현재 플레이어 `Direction` | 적용됨 |
| `map_id` | `MapTransition.target_map_id` | 요청만 기록; 맵 미변경 |
| `player.tile_x/y` | `MapTransition.target_position` | 요청만 기록; 위치 미변경 |
| 이름/레벨/HP/MP/XP | 플레이어 컴포넌트 | 적용 코드 없음 |
| `map_changes` | `MapData.tiles` | 읽거나 적용하는 코드 없음 |

`restore_loaded_data_system`이 실제로 변경하는 것은 인벤토리와 방향뿐이며, 나머지 스탯은
TODO다
([`save_load_system.rs:165-190`](../../avej-game/src/systems/save_load_system.rs#L165-L190)).

## 6. `MapTransition` 요청 구조

`MapTransition`은 큐가 아니라 두 `Option` 필드를 가진 **단일 슬롯**이다.

```mermaid
classDiagram
    class MapTransition {
        +Option~u32~ target_map_id
        +Option~tuple~ target_position
        +schedule(map_id, pos)
    }
    class Map01Script {
        +on_event(On, 9)
    }
    class load_game_system {
        +F6
    }
    class check_portal_system {
        +On event id 7
    }
    class map_transition_system {
        +consume request
    }

    Map01Script ..> MapTransition : schedule 2 and 10,10
    load_game_system ..> MapTransition : schedule saved map and pos
    check_portal_system ..> MapTransition : schedule test portal
    map_transition_system ..> MapTransition : read and clear
```

`schedule`을 다시 호출하면 이전 목표를 덮어쓴다. 현재 생산자와 소비자의 등록 상태는
다음과 같다.

| 경로 | 요청 내용 | 앱 스케줄 등록 |
|---|---|---|
| Map01 `On` 이벤트 ID 9 | Map02, `(10, 10)` | trigger system은 등록됨; 요청 생성 가능 |
| F6 `load_game_system` | 저장된 map ID와 플레이어 타일 | 등록됨; 요청 생성 가능 |
| `check_portal_system` | 이벤트 ID 7에 따라 Map01/02 테스트 이동 | **미등록** |
| `map_transition_system` | 요청 소비 및 초기화 | **미등록** |

`GamePlugin::build`의 전체 시스템 등록 목록에는 저장/복원/로드는 있지만
`map_transition_system`과 `check_portal_system`이 없다
([`core/mod.rs:45-93`](../../avej-game/src/core/mod.rs#L45-L93)). 단순히 함수에
`#[allow(dead_code)]`가 붙었다는 사실뿐 아니라, 실제 entrypoint와 플러그인 등록 경로를
대조해 확인한 결과다.

## 7. 현재 실행 경로와 휴면 전환 경로

### 7.1 현재 실제 경로

```mermaid
flowchart TD
    Request{전환 요청 생산}
    MapEvent["Map01 On event 9"] --> Request
    Load["F6 load_game_system"] --> Request
    Request --> Resource["MapTransition에 target 저장"]
    Resource --> NoConsumer["등록된 consumer 없음"]
    NoConsumer --> SameMap["MapData와 CurrentMapScript 유지"]
    NoConsumer --> SamePosition["플레이어 위치 유지"]

    Load --> Pending["LoadedGameData"]
    Pending --> Partial["현재 플레이어 Inventory와 Direction만 복원"]
```

즉, 화면에서 Map01 진입 메시지가 출력되고 키가 제거된 뒤
`transition.schedule(2, Some((10, 10)))`가 실행될 수는 있지만
([`map01.rs:184-208`](../../avej-game/src/maps/map01.rs#L184-L208)), 실제 맵 제거/로드는
일어나지 않는다.

### 7.2 코드에는 있으나 실행되지 않는 전환 함수

`map_transition_system`을 향후 스케줄에 등록한다고 가정했을 때 함수 자체가 수행하도록
작성된 단계는 다음과 같다. 아래는 **현재 실행 결과가 아니라 휴면 코드의 제어 흐름**이다.

```mermaid
sequenceDiagram
    participant System as map_transition_system
    participant Request as MapTransition
    participant Old as MapEntity query
    participant Loader as map_loader::load_map
    participant Map as MapData
    participant Renderer as map_renderer
    participant Player as Player entity

    System->>Request: target_map_id 확인
    alt 요청 있음
        System->>Old: 모든 MapEntity despawn 예약
        System->>Loader: load_map(target_map_id)
        Loader->>Loader: assets/maps/mapNN.json 읽기 및 검증
        alt 로드 성공
            Loader-->>System: new MapData
            System->>Map: 기존 리소스 교체 또는 삽입
            System->>Renderer: 타일 렌더 + NPC 스폰
            alt 기존 플레이어 있음
                System->>Player: Transform과 TilePosition 변경
            else 플레이어 없음
                System->>Renderer: spawn_player
            end
        else 로드 실패
            Loader-->>System: MapLoadError
        end
        System->>Request: target_map_id와 position 초기화
    end
```

이 함수는 `MapEntity`가 붙은 타일, NPC, 그림자 엔티티를 제거 대상으로 삼는다. 타일과
NPC는 renderer에서 `MapEntity`를 받으며
([`map_renderer.rs:227-246`](../../avej-game/src/systems/map_renderer.rs#L227-L246),
[`map_renderer.rs:130-147`](../../avej-game/src/systems/map_renderer.rs#L130-L147)), 그림자도
생성 시 같은 표식을 받는다
([`shadow.rs:99-118`](../../avej-game/src/systems/shadow.rs#L99-L118)). 플레이어는
`MapEntity`가 아니므로 유지한 뒤 위치만 바꾸도록 되어 있다.

## 8. 코드 기반 맵과 JSON 기반 맵의 단절

현재 저장소에는 서로 다른 두 로딩 경로가 있다.

```mermaid
flowchart LR
    subgraph Active["현재 초기 실행 경로"]
        RustMap["Map01Script Rust constants"] --> Common["load_map_data_common"]
        Common --> RuntimeMap["MapData"]
        RustMap --> CurrentScript["CurrentMapScript = Map01Script"]
    end

    subgraph Dormant["미등록 전환 함수의 경로"]
        Id["target_map_id"] --> Path["assets/maps/mapNN.json"]
        Path --> JsonLoader["map_loader::load_map"]
        JsonLoader --> RuntimeMap2["MapData replacement"]
        RuntimeMap2 -.-> MissingScript["CurrentMapScript는 교체하지 않음"]
    end
```

### 8.1 현재 맵 자산 현황

`assets/maps`에서 `mapNN.json` 패턴으로 존재하는 파일은 `map02.json` 하나다. 이 파일은
이름과 달리 헤더에 `map_id: 1`, `width: 63`, `height: 25`를 선언한다
([`map02.json:1-5`](../../avej-game/assets/maps/map02.json#L1-L5)). 이벤트 23개와 NPC 3개를
포함하며 코드 기반 Map01의 규모와 구성에 가깝다.

| 목표 ID | JSON 로더 경로 | 파일 존재 | 코드 기반 스크립트 |
|---:|---|---|---|
| 0 | `assets/maps/map00.json` | 없음 | 없음 |
| 1 | `assets/maps/map01.json` | 없음 | `Map01Script` 있음 |
| 2 | `assets/maps/map02.json` | 있음, 내부 `map_id`는 1 | `Map02Script` 있음 |
| 3 | `assets/maps/map03.json` | 없음 | `Map03Script` 있음 |

따라서 전환 시스템을 단순 등록하기만 해도 하나의 일관된 맵 시스템이 완성되는 것은
아니다.

- 초기 Map01은 Rust 상수와 `Map01Script`를 사용한다.
- 전환 함수는 JSON만 읽고 `Map02Script`/`Map03Script`를 생성하지 않는다.
- 전환 함수는 `CurrentMapScript.on_unload`, 새 스크립트의 `on_load`,
  `CurrentMapScript` 교체를 수행하지 않는다.
- JSON의 `map_id`는 요청 ID와 일치하는지 검증하지 않는다. 검증 함수는 크기, 행 너비,
  이벤트/NPC 위치만 확인한다
  ([`map_loader.rs:57-101`](../../avej-game/src/systems/map_loader.rs#L57-L101)).

이 상태에서 휴면 전환 함수를 등록해 Map02로 이동하면 JSON 타일/NPC는 로드될 수 있지만,
이벤트 위임 객체는 계속 `Map01Script`로 남는다.

## 9. 위치 처리와 범위

전환 함수는 목표 위치가 있으면 이를 그대로 쓰고, 없으면 새 맵 중앙을 쓴다. 목표 위치가
맵 범위 안인지 별도로 확인하지 않은 채 다음 식으로 월드 Y를 계산한다.

```text
world_y = (map_data.height - target_y - 1) * TILE_HEIGHT + TILE_HEIGHT / 2
```

근거는 [`map_transition.rs:48-65`](../../avej-game/src/systems/map_transition.rs#L48-L65)다.

Map01은 Map02 목표로 `(10, 10)`을 예약한다. 코드 기반 `Map02Script`의 데이터는 10행,
최대 10열이므로 유효 인덱스는 `0..=9`다
([`map02.rs:7-18`](../../avej-game/src/maps/map02.rs#L7-L18)). 따라서 향후 전환을 코드 기반
Map02로 통합할 경우 `(10, 10)`은 범위 밖이다. 반면 현재 휴면 JSON 로더가 읽는
`map02.json`은 63×25이므로 같은 좌표가 범위 안이다. 이 차이는 두 로딩 계통을 통합할 때
반드시 해소해야 한다.

```mermaid
flowchart TD
    Scheduled["Map01 schedules position 10,10"] --> LoaderChoice{어떤 Map02를 쓰는가}
    LoaderChoice -->|"Rust Map02Script 10 x 10"| Invalid["범위 밖: x와 y의 최댓값은 9"]
    LoaderChoice -->|"현재 map02.json 63 x 25"| Valid["좌표 자체는 범위 안"]
    Invalid --> NeedValidation["전환 전에 is_valid_position 검증 필요"]
    Valid --> IdentityIssue["하지만 JSON 내부 map_id는 1"]
```

## 10. 전환 시 빠져 있는 수명주기 상태

미등록 `map_transition_system`의 구현만 기준으로 해도 다음 상태는 전환에 맞춰 처리되지
않는다.

| 상태 | 현재 전환 함수의 처리 |
|---|---|
| `CurrentMapScript` | 교체하지 않음; `on_unload`/`on_load` 호출 없음 |
| `LastTriggerTile` | 초기화하지 않음 |
| `FocusCache` | 초기화하지 않음 |
| `TimeEvents` | 이전 이벤트를 비우거나 틱을 재설정하지 않음 |
| `ActiveEvents` | 처리 없음; 현재 다른 곳에서도 실사용되지 않음 |
| `EventFlags` | 유지됨; 맵 간 영속 플래그라면 의도일 수 있으나 계약이 문서화되지 않음 |
| 포커스 하이라이트 | `MapEntity`가 아니며 전환 함수에서 직접 제거하지 않음 |
| 카메라 | 기존 카메라 유지; follow system이 플레이어를 추적 |
| 플레이어 | 기존 엔티티 유지, Transform/TilePosition만 변경 |

여기서 `EventFlags` 유지와 카메라 유지는 반드시 버그라는 뜻이 아니다. 다만 전환 계약이
코드에 명시되어 있지 않으므로, 통합 시 “맵별 상태”와 “게임 전체 상태”를 구분해야 한다.

## 11. 실패 시 동작

### 저장 실패

- 플레이어 쿼리가 비어 있으면 저장하지 않고 로그를 남긴다.
- JSON 직렬화, 파일 생성, 파일 쓰기 오류를 각각 로그로 출력한다.
- `File::create`이므로 성공적으로 열리면 기존 파일은 덮어쓴다.

### 로드 실패

- 파일 열기/읽기/JSON 파싱 실패 시 기존 월드 상태를 유지하고 반환한다.
- 상위 버전 파일은 거부하지 않고 경고 후 계속 적용한다.

### 휴면 맵 전환 함수의 로드 실패

전환 함수는 새 맵 로드 전에 기존 `MapEntity`에 despawn 명령을 발행한 뒤 JSON을 읽는다
([`map_transition.rs:21-28`](../../avej-game/src/systems/map_transition.rs#L21-L28)). 로드 실패
분기에서도 마지막에 요청 슬롯을 초기화한다
([`map_transition.rs:75-83`](../../avej-game/src/systems/map_transition.rs#L75-L83)). 따라서 이
함수를 활성화할 때는 실패 시 기존 맵 보존이 실제로 보장되는지 별도 검증과 개선이
필요하다. 현재는 미등록이므로 이 실패 경로는 일반 실행에서 발생하지 않는다.

## 12. 통합 구현 시 필요한 계약

현재 코드를 하나의 완성된 흐름으로 만들려면 최소한 다음 계약이 필요하다. 이 절은 현재
구현 설명이 아니라, 위에서 확인한 단절을 해소하기 위한 체크리스트다.

1. 맵 ID에서 `MapScript`와 맵 데이터를 함께 생성하는 단일 팩토리 또는 레지스트리.
2. 새 맵의 `MapData.map_id`를 요청 ID와 일치시키는 명시적 대입 및 검증.
3. 목표 타일 범위/이동 가능 여부 검증과 안전한 기본 위치.
4. `on_unload` → 맵 엔티티 정리 → 새 데이터/스크립트 설치 → `on_load` → 렌더/스폰의
   명확한 순서.
5. `LastTriggerTile`, `FocusCache`, `TimeEvents` 등 맵 문맥 리소스의 유지/초기화 정책.
6. 로드 완료 신호 뒤에 위치·인벤토리·방향·스탯·맵 변경을 원자적으로 적용하는 복원 단계.
7. 전환 실패 시 기존 맵을 유지하거나 복구할 수 있는 순서.
8. Map01→Map02, 다른 맵에서 복귀, F5→F6 왕복, 오래되거나 잘못된 저장 파일에 대한 테스트.

권장 완료 조건을 흐름으로 표현하면 다음과 같다.

```mermaid
flowchart LR
    Request["TransitionRequest"] --> Validate["대상 맵 및 위치 검증"]
    Validate --> Prepare["새 MapData와 MapScript 준비"]
    Prepare --> Unload["old_script.on_unload"]
    Unload --> Cleanup["MapEntity 정리"]
    Cleanup --> Install["MapData.map_id 및 CurrentMapScript 교체"]
    Install --> Reset["맵 문맥 리소스 초기화"]
    Reset --> LoadHook["new_script.on_load"]
    LoadHook --> Render["타일/NPC 렌더 및 플레이어 배치"]
    Render --> Restore["선택적 SaveData 복원"]
    Restore --> Complete["요청 완료 처리"]
```

## 13. 관련 문서

- [핵심 상태와 ECS 리소스](./03-core-state-and-resources.md)
- [기존 Rust/Bevy 프로젝트 구조 문서](../02-rust-bevy-project-structure.md)
