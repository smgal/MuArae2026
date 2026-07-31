# 맵 데이터, 이벤트, Search/Look 구조

> 기준: 2026-07-31의 실제 Rust/Bevy 코드. 원본 Pascal 문서의 의도보다 현재 `GamePlugin`에 등록된 실행 경로를 우선한다.

## 1. 개요

현재 맵은 `MapData` 리소스 하나가 타일, 이벤트, NPC 스폰 정의를 함께 소유한다. Map01은 코드 안의 유니코드 문자열을 타일 ID 배열로 변환해 시작 시 이 리소스를 채운다. 이벤트 실행은 별도 이벤트 버스가 아니라 `maps/mod.rs`의 exclusive system이 직접 수집하고 현재 `MapScript`에 전달한다.

```mermaid
flowchart LR
    SRC["맵 코드의 MAP_DATA<br/>MAP_EVENTS / MAP_NPCS"] --> LOAD["on_load + load_map_data_common"]
    LOAD --> DATA["MapData 리소스"]
    DATA --> RENDER["타일/NPC 렌더링"]
    DATA --> COLLISION["충돌 판정"]
    DATA --> FOCUS["인접 타일 포커스"]
    DATA --> ON["현재 타일 On 검사"]
    FOCUS --> INPUT["Search / Look / Action / Open / Talk"]
    ON --> SCRIPT["CurrentMapScript.on_event"]
    INPUT --> SCRIPT
```

Search와 Look은 넓은 범위를 훑는 탐색 알고리즘이 아니다. 둘 다 `FocusCache`가 가리키는 **한 개의 인접 타일**에서 미리 등록된 `MapEvent`를 실행하는 방식이다.

## 2. 관련 파일과 역할

| 파일 | 주요 타입/함수 | 역할 | 상태 |
|---|---|---|---|
| [`resources/map_data.rs`](../../avej-game/src/resources/map_data.rs) | `MapData`, `MapEvent`, `EventType`, `NPCSpawn` | 런타임 맵 데이터의 중심 모델 | 사용 중 |
| [`maps/mod.rs`](../../avej-game/src/maps/mod.rs) | `load_map_data_common`, `char_to_tile_id`, `handle_map_triggers_exclusive`, `LastTriggerTile` | 코드 맵 로딩, 트리거 수집과 스크립트 위임 | 사용 중 |
| [`maps/map01.rs`](../../avej-game/src/maps/map01.rs) | `MAP_DATA`, `MAP_EVENTS`, `MAP_NPCS`, `Map01Script` | 현재 시작 맵의 데이터와 이벤트 결과 | 사용 중 |
| [`maps/map02.rs`](../../avej-game/src/maps/map02.rs) | 같은 형태의 로컬 데이터/스크립트 | 방 맵 데이터와 이벤트 결과 | 컴파일되지만 현재 전환 경로 미연결 |
| [`maps/map03.rs`](../../avej-game/src/maps/map03.rs) | 같은 형태의 로컬 데이터/스크립트 | 사막 맵 데이터와 이벤트 결과 | 컴파일되지만 현재 전환 경로 미연결 |
| [`systems/focus_system.rs`](../../avej-game/src/systems/focus_system.rs) | `focus_detection_system` | 인접 NPC/문/맵 이벤트를 FocusType으로 변환 | 사용 중 |
| [`systems/event_manager.rs`](../../avej-game/src/systems/event_manager.rs) | `find_events_at_position` | 좌표의 이벤트를 반환하는 도우미 | 런타임 미사용 |
| [`resources/event_state.rs`](../../avej-game/src/resources/event_state.rs) | `EventFlags`, `ActiveEvents` | 영속 플래그와 활성 이벤트 목록 모델 | `EventFlags` 일부 사용, `ActiveEvents` 미사용 |
| [`resources/time_events.rs`](../../avej-game/src/resources/time_events.rs) | `TimeEvents`, `TimeEvent` | 상대 시간 이벤트 예약과 만료 검사 | 사용 중 |
| [`core/tiles.rs`](../../avej-game/src/core/tiles.rs) | 타일 범위와 속성 함수 | 이동/시야/Look 가능 속성 정의 | 이동/시야 함수 사용, `is_lookable_tile` 미사용 |
| [`resources/map_transition.rs`](../../avej-game/src/resources/map_transition.rs) | `MapTransition` | 다음 맵 ID와 위치 예약 | 예약은 되지만 처리 시스템 미등록 |
| [`systems/map_loader.rs`](../../avej-game/src/systems/map_loader.rs) | `load_map` | JSON 맵 동기 로더와 검증 | 비활성 전환 시스템에서만 참조 |

## 3. `MapData` 모델

```mermaid
classDiagram
    class MapData {
        u32 map_id
        u32 width
        u32 height
        Vec tiles
        Vec events
        Vec npcs
        get_tile(x, y)
        set_tile(x, y, id)
        is_valid_position(x, y)
    }
    class MapEvent {
        tuple pos
        EventType event_type
        i32 id
        i32 flag
    }
    class EventType {
        On
        Open
        Read
        ReadQuery
        Search
        SearchQuery
        Action
        Time
    }
    class NPCSpawn {
        i32 char_type
        tuple pos
        String name
    }

    MapData "1" *-- "many" MapEvent
    MapData "1" *-- "many" NPCSpawn
    MapEvent --> EventType
```

### 3.1 필드 의미

| 필드 | 의미 | 현재 사용상 주의점 |
|---|---|---|
| `map_id` | 맵 식별자 | `Map01/02/03Script::on_load`가 설정하지 않아 코드 맵에서는 기본값 0이 유지된다. |
| `width`, `height` | 타일 단위 크기 | 유니코드 문자열 중 가장 긴 행과 행 개수로 계산한다. |
| `tiles[y][x]` | 타일 ID | Y가 아래로 증가하는 배열 좌표계다. |
| `events` | 위치 기반 이벤트 목록 | 포커스 및 On 트리거가 매번 선형 순회한다. |
| `npcs` | 스폰 정의 | 렌더러가 엔티티로 변환하며 배열 인덱스를 `NpcId`로 쓴다. |
| `MapEvent.id` | 맵 스크립트 분기 ID | 맵별 의미를 가지며 전역 ID가 아니다. |
| `MapEvent.flag` | 원본 데이터의 이벤트 플래그 | 현재 트리거 활성/비활성 판정에는 사용하지 않는다. |

`MapEvent.flag`와 `EventFlags`는 자동으로 연결되지 않는다. 예를 들어 Map01 대화는 `EventFlags`의 1001, 1002, 2002 값을 직접 읽고 쓰지만, `MAP_EVENTS`의 `flag` 값으로 이벤트를 필터링하지 않는다.

## 4. 코드 맵 로딩 방식

### 4.1 Map01의 공통 로더

Map01은 `load_map_data_common`을 사용한다.

```mermaid
flowchart TD
    ASCII["MAP_DATA: &[&str]"] --> WIDTH["각 행의 char 개수 중 최댓값"]
    WIDTH --> ROWS["각 문자를 char_to_tile_id로 변환"]
    ROWS --> PAD["짧은 행을 tile 0으로 패딩"]
    EVENTS["MAP_EVENTS 튜플"] --> EVENTOBJ["Vec<MapEvent>"]
    NPCS["MAP_NPCS 튜플"] --> NPCOBJ["Vec<NPCSpawn>"]
    PAD --> ASSIGN["기존 MapData 리소스 필드 교체"]
    EVENTOBJ --> ASSIGN
    NPCOBJ --> ASSIGN
```

공통 문자 매핑 예시는 다음과 같다.

| 문자 범주 | 예 | 타일 ID 범위/값 |
|---|---|---|
| 바닥 | 전각 공백, `▣`, `⊙`, `▒` | 0..8 일부 |
| 계단 | `↖`, `↗`, `↙`, `↘` | 14..17 |
| 벽 | `▦`, `▩`, `▤`, `▥` | 18, 19, 20, 27 |
| 문 | `＃`, `３`, `＊`, `８`, `！`, `１`, `Ｎ` | 36..43 |
| 오브젝트 | `♧`, `◆`, `◇`, `Œ`, `♀` 등 | 54..76 일부 |
| 이동형 오브젝트 | `≠`, `€` | 144, 145 |

알 수 없는 문자는 타일 0으로 변환된다. 행 패딩도 타일 0이므로 오타 또는 누락 문자가 통행 가능한 바닥으로 바뀔 수 있다.

### 4.2 Map02와 Map03의 차이

Map02는 공통 로더를 쓰지 않고 같은 파싱 절차와 문자 매핑을 자체 구현한다. Map03도 자체 구현하며 다음과 같이 맵 전용 의미를 부여한다.

| Map03 문자 | 타일 ID | 의미 |
|---|---:|---|
| 전각 공백 | 4 | 녹색 바닥 |
| `▦` | 20 | 벽 |
| `◇` | 65 | 책장 계열 오브젝트 |
| 그 외 | 0 | 기본 타일 |

```mermaid
flowchart LR
    COMMON["maps/mod.rs<br/>공통 문자 매핑"] --> MAP01["Map01"]
    LOCAL2["map02.rs<br/>복제된 문자 매핑"] --> MAP02["Map02"]
    LOCAL3["map03.rs<br/>맵 전용 문자 매핑"] --> MAP03["Map03"]
```

맵별 표현을 허용하는 장점이 있지만, 공통 타일 문자를 추가하거나 수정할 때 Map02의 복제 매핑과 차이가 생길 수 있다.

### 4.3 코드 맵과 JSON 맵의 병존

현재 저장소에는 두 로딩 경로가 있다.

```mermaid
flowchart TD
    START["Startup"] --> CODESCRIPT["Map01Script.on_load"]
    CODESCRIPT --> CODEDATA["Rust 상수에서 MapData 구성"]

    SCHEDULE["MapTransition.schedule"] -.-> INACTIVE["map_transition_system<br/>GamePlugin 미등록"]
    INACTIVE -.-> JSONLOAD["map_loader::load_map"]
    JSONLOAD -.-> JSONDATA["assets/maps/mapNN.json"]
```

실행 중인 시작 경로는 코드 맵이다. JSON 로더는 `map_transition_system`에서 호출되지만 그 시스템이 현재 `GamePlugin`에 등록되어 있지 않다. 또한 `assets/maps/map02.json`의 실제 `map_id` 값은 1이고 내용은 큰 63×25 맵 형태라서 파일명만 보고 코드의 10×10 Map02와 동일한 데이터라고 가정하면 안 된다.

## 5. 이벤트 타입과 발생 원천

| `EventType` | 발생 조건 | 대상 위치 | 현재 생성 여부 |
|---|---|---|---|
| `On` | 플레이어의 타일 위치가 바뀌고 새 위치에 On 이벤트가 있음 | 플레이어 현재 타일 | 사용 중 |
| `Open` | Open 포커스에서 범용 액션 | 바라보는 인접 타일 | 사용 중 |
| `Read` | Look 포커스에서 `R`, UI `보다`, 범용 액션 | 바라보는 인접 타일 | 사용 중 |
| `ReadQuery` | 조회 단계용 타입 | 정의만 있음 | 생성 경로 없음 |
| `Search` | Search 포커스에서 `S`, UI `탐색`, 범용 액션 | 바라보는 인접 타일 | 사용 중 |
| `SearchQuery` | 검색 전 조회 단계용 타입 | 정의만 있음 | 생성 경로 없음 |
| `Action` | Action 포커스에서 범용 액션 | 바라보는 인접 타일 | 사용 중 |
| `Time` | 예약한 틱 도달 | 위치 없음 | 사용 중 |

Talk는 `EventType`이 아니다. NPC 포커스는 `MapScript::on_talk`로 별도 전달된다.

```mermaid
flowchart TD
    MOVE["플레이어 타일 변경"] --> ONCOLLECT["On 이벤트 수집"]
    FOCUS["FocusCache"] --> INPUT{입력 종류}
    INPUT --> READ["Read"]
    INPUT --> SEARCH["Search"]
    INPUT --> ACTION["Action"]
    INPUT --> OPEN["Open"]
    CLOCK["TimeEvents.check"] --> TIME["Time"]
    ONCOLLECT --> LIST["triggers Vec"]
    READ --> LIST
    SEARCH --> LIST
    ACTION --> LIST
    OPEN --> LIST
    TIME --> LIST
    LIST --> LOOP["등록 순서대로 on_event 호출"]
```

트리거 벡터에는 On, 입력 액션, Time 순서로 추가된다. 한 위치에 On 이벤트가 여러 개면 모두 추가된다. Talk 응답은 이 이벤트 벡터를 모두 실행한 뒤 처리한다.

## 6. On 이벤트

`LastTriggerTile` 리소스가 마지막으로 검사한 플레이어 타일을 기억한다.

```mermaid
stateDiagram-v2
    [*] --> Unknown
    Unknown --> Entered: 첫 플레이어 위치 관찰
    Entered --> Staying: 같은 좌표 유지
    Staying --> Staying: 같은 좌표 유지
    Staying --> Entered: 다른 좌표로 이동
    Entered --> FireOn: 새 좌표에 On 이벤트 존재
    Entered --> NoEvent: 새 좌표에 On 이벤트 없음
    FireOn --> Staying
    NoEvent --> Staying
```

중요한 동작은 다음과 같다.

- 같은 타일에 머무는 동안 On 이벤트는 반복되지 않는다.
- 다른 타일로 나갔다 돌아오면 다시 실행된다.
- `Changed<TilePosition>` 쿼리를 사용하지 않고 좌표 값을 직접 비교한다.
- 맵 전환 때 `LastTriggerTile`을 초기화하는 현재 연결은 없다. 전환 후 같은 좌표에서 시작하면 첫 On 이벤트가 생략될 가능성이 있다.
- `MapEvent.flag`나 `EventFlags`로 On 이벤트를 자동 차단하지 않는다.

Map01에서는 On ID 1..9가 위치별 독백, 튜토리얼, 맵 전환 예약을 담당한다.

## 7. Search 방식

### 7.1 실제 검색 흐름

```mermaid
sequenceDiagram
    participant Focus as focus_detection_system
    participant Cache as FocusCache
    participant User as 사용자
    participant Trigger as handle_map_triggers_exclusive
    participant Script as MapScript
    participant InvQ as InventoryActionQueue

    Focus->>Focus: 인접 타일의 MapData.events 순회
    Focus->>Cache: Search + event_id 저장
    User->>Trigger: S / UI 탐색 / 범용 액션
    Trigger->>Cache: Search인지 확인
    Trigger->>Script: on_event(Search, event_id)
    opt 아이템 획득 이벤트
        Script->>InvQ: AddItem 큐 추가
    end
```

Search에는 반경, 가시선, 확률, 능력치 판정이 없다. 대상 선택은 포커스 시스템이 하고, 결과는 맵 스크립트의 `match event_id`에 하드코딩되어 있다.

### 7.2 현재 Search 이벤트

| 맵 | 위치 | ID | 현재 스크립트 결과 | 런타임 도달성 |
|---|---:|---:|---|---|
| Map01 | `(7, 17)` | 1 | 열쇠가 없으면 의문의 열쇠 ID 1을 큐에 추가, 이미 있으면 빈 캐비넷 메시지 | 도달 가능 |
| Map02 | `(1, 3)` | 1 | 아이템 ID 2를 큐에 추가하고 리모콘 문구 출력 | 현재 맵 전환 미연결 |
| Map02 | `(8, 1)` | 2 | 포스터 설명 | 현재 맵 전환 미연결 |
| Map02 | `(8, 5)` | 3 | 모니터 메모 설명 | 현재 맵 전환 미연결 |

Map01의 `SearchQuery` 분기는 “반짝이는 금속 조각이 보인다”라는 사전 설명을 출력하도록 작성되어 있지만 현재 트리거는 `SearchQuery`를 만들지 않는다. 따라서 일반 플레이 경로에서는 Search 본 동작만 호출된다.

Map02 Search ID 1은 매번 아이템을 추가하므로, 해당 스크립트가 활성화되면 중복 획득 방지 조건이 없다. 또한 아이템 ID 2는 Map01에서는 “내 방 열쇠”로 사용되지만 `ItemRegistry`에는 “치유 물약”으로 등록되어 있고 Map02 주석/문구에서는 TV 리모콘으로 취급된다. ID 의미가 시스템 간에 통일되어 있지 않다.

## 8. Look/Read 방식

```mermaid
flowchart LR
    EVENT["인접 타일의 EventType::Read"] --> FTYPE["FocusType::Look"]
    FTYPE --> CACHE["FocusCache.event_id"]
    KEY["R 또는 UI 보다<br/>A / Enter / Space"] --> DISPATCH["EventType::Read로 변환"]
    CACHE --> DISPATCH
    DISPATCH --> SCRIPT["MapScript.on_event"]
    SCRIPT --> CONSOLE["ConsoleLog 이벤트 메시지"]
```

현재 Read 이벤트는 Map01의 다섯 문 표지에만 정의되어 있다.

| Map01 위치 | Read ID | 설명 대상 |
|---:|---:|---|
| `(35, 10)` | 1 | 401호 |
| `(25, 10)` | 2 | 402호 |
| `(15, 10)` | 3 | 403호 |
| `(7, 10)` | 4 | 404호 |
| `(3, 13)` | 5 | 405호 |

`core/tiles.rs`에는 오브젝트와 이름표 문을 판별하는 `is_lookable_tile` 함수가 있지만 포커스 시스템이 호출하지 않는다. 즉 타일 속성만으로 Look이 생기지 않고 반드시 해당 좌표에 `EventType::Read`가 등록되어 있어야 한다.

`ReadQuery`도 Map01에서 `Read`와 같은 결과를 처리하도록 작성되어 있지만 현재 생성되지 않는다.

## 9. Action과 Open

### 9.1 Action

Action 이벤트는 포커스한 오브젝트에 범용 액션을 실행할 때만 발생한다. 별도의 Action 전용 키는 없고 `A`, `Enter`, `Space`, UI `액션`을 사용한다.

| 맵 | 위치 | ID | 결과 | 런타임 도달성 |
|---|---:|---:|---|---|
| Map02 | `(1, 1)` | 1 | 아이템 ID 2 보유 시 TV 켜기 메시지 | 현재 전환 미연결 |
| Map02 | `(7, 1)` | 2 | 스크립트 분기 없음 | 현재 전환 미연결 |
| Map03 | `(15, 1)` | 1 | Map02 복귀 예정 메시지, 실제 전환 TODO | 현재 전환 미연결 |
| Map03 | `(15, 7)` | 2 | 스크립트 분기 없음 | 현재 전환 미연결 |

### 9.2 Open 이벤트가 있는 문

```mermaid
flowchart TD
    DOOR["인접 타일 ID 36..43"] --> FIND["같은 좌표 Open 이벤트 검색"]
    FIND --> HAS{event_id가 있는가?}
    HAS -->|예| SCRIPT["MapScript.on_event(Open, id)"]
    SCRIPT --> RULES["열쇠/서사/좌표별 규칙"]
    RULES --> MUTATE["타일 ID 변경"]
```

Map01은 401~405호 문과 계단 입구에 Open 이벤트를 둔다. 특히 404호 문은 인벤토리에 아이템 ID 2가 있어야 42에서 43으로 열린다. 닫을 때는 다시 42로 바꾼다.

### 9.3 Open 이벤트가 없는 문

```mermaid
flowchart TD
    DOOR["문 타일 포커스"] --> NOID["Open 이벤트 없음"]
    NOID --> ACTION["범용 액션"]
    ACTION --> XOR["new_tile_id = tile_id XOR 1"]
    XOR --> DATA["MapData 변경"]
    DATA --> SPRITE["해당 타일 Sprite 즉시 교체"]
    DATA --> SHADOW["ShadowCaster 추가/제거"]
```

문 ID가 닫힘/열림의 짝수·홀수 쌍으로 배치되어 있다는 전제의 자동 토글이다. Open 이벤트가 있으면 자동 토글을 하지 않고 맵 스크립트가 전적으로 처리한다.

Map02의 Open ID 1은 `MapData::set_tile`만 호출한다. 이 경우 일반 `update_map_tiles_system`이 변경된 리소스를 감지해 스프라이트를 갱신한다. Map01과 자동 문은 `set_tile_and_update_sprite`를 써서 타일 스프라이트와 그림자 상태까지 즉시 동기화한다.

## 10. Time 이벤트

`TimeEvents`는 0.05초마다 한 틱, 즉 20 Hz로 증가한다. `register(offset, id)`는 현재 틱에 상대 오프셋을 더한 절대 틱을 저장한다.

```mermaid
sequenceDiagram
    participant Script as MapScript.on_load/on_event
    participant Times as TimeEvents
    participant Trigger as handle_map_triggers_exclusive

    Script->>Times: register(relative_tick, event_id)
    loop 매 PreUpdate
        Trigger->>Times: update(delta_secs)
        Times->>Times: 0.05초당 current_tick 증가
        Trigger->>Times: check()
        Times-->>Trigger: 만료된 event_id 목록
    end
    Trigger->>Script: on_event(Time, event_id)
```

| 속성 | 현재 값/동작 |
|---|---|
| 틱 속도 | 20 ticks/sec |
| 최대 대기 이벤트 | 10개 |
| 정렬 | 절대 틱 오름차순 |
| 같은 틱 이벤트 | 모두 반환 |
| 일시정지 연동 | 없음 |
| 맵 전환 시 초기화 | 없음 |
| 등록 실패 처리 | 호출자가 반환값을 대부분 무시 |

Map01은 로드 시 100틱 뒤 ID 1을 예약하고, Time ID 1이 다시 60틱 뒤 ID 2를 예약한다. On ID 1은 100틱 뒤 Time ID 3을 예약한다.

## 11. 맵별 이벤트 현황

```mermaid
flowchart LR
    MAP01["Map01<br/>현재 활성"] --> M1ON["On 13개 위치 / ID 1..9"]
    MAP01 --> M1OPEN["Open 6개"]
    MAP01 --> M1READ["Read 5개"]
    MAP01 --> M1SEARCH["Search 1개"]

    MAP02["Map02<br/>스크립트 미활성"] --> M2ON["On 1개"]
    MAP02 --> M2OPEN["Open 1개"]
    MAP02 --> M2SEARCH["Search 3개"]
    MAP02 --> M2ACTION["Action 2개"]

    MAP03["Map03<br/>스크립트 미활성"] --> M3ON["On 2개"]
    MAP03 --> M3ACTION["Action 2개"]
```

Map01의 On ID 9는 세 위치에 중복 등록되어 있으며 동일한 Map02 전환 예약 분기를 실행한다. 이벤트 수와 ID 수는 같지 않을 수 있다.

## 12. 현재 구현과 미완성 경계

### 현재 동작

- 유니코드 코드 맵을 `tiles[y][x]`로 파싱
- 이벤트/NPC 튜플을 런타임 구조체로 변환
- 인접 한 타일의 Read/Search/Action/Open 포커스
- 현재 타일 진입 시 On 이벤트
- 실시간 기반 Time 이벤트
- 이벤트 ID를 맵별 Rust `match` 분기로 처리
- 문 타일의 이벤트 기반 또는 자동 토글

### 미연결 또는 미완성

- `ReadQuery`, `SearchQuery` 발생 경로
- `MapEvent.flag`를 이용한 활성 조건
- `ActiveEvents` 리소스
- `event_manager::find_events_at_position`을 통한 중앙화된 조회
- 타일 속성 `is_lookable_tile`과 Look 포커스의 연결
- 코드 맵의 `MapData.map_id` 설정
- Map02/Map03 코드 스크립트로 전환하는 팩토리와 로드 경로
- 맵 전환 시 `LastTriggerTile`, `FocusCache`, `TimeEvents` 초기화 정책
- Map03에서 Map02로 돌아가는 실제 전환

## 13. 데이터 추가 시 확인 목록

```mermaid
flowchart TD
    ADD["새 상호작용 추가"] --> POS["좌표가 width/height 안인지 확인"]
    POS --> TILE["바라볼 수 있는 인접 위치인지 확인"]
    TILE --> EVENT["MAP_EVENTS에 EventType/id 추가"]
    EVENT --> SCRIPT["해당 MapScript.on_event 분기 추가"]
    SCRIPT --> OUTPUT["로그/인벤토리/타일 변경 경로 선택"]
    OUTPUT --> DUP["같은 타일의 이벤트 배열 순서 확인"]
    DUP --> STATE["반복 실행과 플래그 정책 확인"]
```

Search/Look을 추가할 때 타일 문자만 배치해서는 동작하지 않는다. 반드시 `MAP_EVENTS` 좌표와 맵 스크립트의 ID 분기를 함께 추가해야 하며, 같은 좌표에 여러 이벤트가 있으면 배열 순서와 포커스 우선순위도 확인해야 한다.
