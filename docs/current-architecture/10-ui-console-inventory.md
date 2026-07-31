# UI, 콘솔 로그, 인벤토리 구조

> 기준: 2026-07-31의 현재 `GamePlugin` 등록 상태. 화면에 버튼이 존재하는지와 버튼이 실제 기능까지 연결되는지를 구분한다.

## 1. 개요

기본 UI는 화면을 좌우 50%로 나눈 고정 비율 레이아웃이다. 왼쪽에는 자동 서사 로그, 맵 뷰, 플레이어 상태가 있고 오른쪽에는 사용자 액션 결과 로그와 여섯 개 버튼이 있다. 인벤토리는 이 레이아웃과 별개로 `I` 키를 눌렀을 때 절대 위치 오버레이를 스폰한다.

```mermaid
flowchart TB
    ROOT["전체 화면 Root: 가로 배치"]
    ROOT --> LEFT["왼쪽 50%"]
    ROOT --> RIGHT["오른쪽 50%"]

    LEFT --> ACTIONLOG["ActionLog 20%<br/>독백·도움말"]
    LEFT --> MAPVIEW["Map View 60%<br/>메인 카메라 viewport"]
    LEFT --> STATUS["Status 20%<br/>이름·HP·MP"]

    RIGHT --> CONSOLE["ConsoleLog 80%<br/>액션 결과·대화"]
    RIGHT --> BUTTONS["Input Buttons 20%"]
    BUTTONS --> B1["액션"]
    BUTTONS --> B2["보다"]
    BUTTONS --> B3["대화"]
    BUTTONS --> B4["탐색"]
    BUTTONS --> B5["인벤"]
    BUTTONS --> B6["설정"]

    OVERLAY["Inventory Overlay<br/>I 키로 별도 스폰"] -.-> ROOT
```

## 2. 관련 파일과 역할

| 파일 | 주요 타입/함수 | 역할 | 상태 |
|---|---|---|---|
| [`ui/layout.rs`](../../avej-game/src/ui/layout.rs) | `setup_ui_layout_system`, `MapViewMarker` | 전체 UI 트리, 로그/상태/버튼 영역 생성 | 사용 중 |
| [`ui/input.rs`](../../avej-game/src/ui/input.rs) | `ButtonAction`, `InputButton`, `UiActionQueue`, `input_ui_system` | 버튼 클릭을 액션 큐로 변환 | 사용 중 |
| [`ui/console.rs`](../../avej-game/src/ui/console.rs) | `LogData`, `ConsoleLog`, `ActionLog`, 렌더/스크롤 시스템 | 두 로그의 데이터와 증분 UI 렌더링 | 사용 중 |
| [`ui/status.rs`](../../avej-game/src/ui/status.rs) | `status_update_system` | 플레이어 이름/HP/MP 텍스트 갱신 | 사용 중 |
| [`ui/camera.rs`](../../avej-game/src/ui/camera.rs) | `update_camera_viewport` | Map View UI 노드에 메인 카메라 viewport 맞춤 | 사용 중 |
| [`ui/inventory.rs`](../../avej-game/src/ui/inventory.rs) | `InventoryUiRoot`, `inventory_ui_system` | `I` 키 기반 인벤토리 오버레이 | 사용 중 |
| [`components/items.rs`](../../avej-game/src/components/items.rs) | `Item`, `Inventory` | 플레이어 아이템 데이터 | 사용 중 |
| [`systems/inventory.rs`](../../avej-game/src/systems/inventory.rs) | `InventoryAction`, `InventoryActionQueue`, `inventory_system` | 큐 기반 인벤토리 변경 | 일부 사용 |
| [`resources/item_registry.rs`](../../avej-game/src/resources/item_registry.rs) | `ItemRegistry`, `ItemInfo` | ID별 표시 이름/설명 | 사용 중, 게임 로직 의미와 불일치 있음 |
| [`core/theme.rs`](../../avej-game/src/core/theme.rs) | 팔레트 | 로그와 포커스 색상 정의 | 사용 중 |
| [`resources/screen_color.rs`](../../avej-game/src/resources/screen_color.rs) | `ScreenColorMask` | 현재 색상 마스크와 팔레트 | 사용 중 |
| [`core/game_state.rs`](../../avej-game/src/core/game_state.rs) | `GameState::Inventory`, `Dialogue`, `Paused` | UI 상태 모델 | App 상태로 미등록 |
| [`ui/dialogue.rs`](../../avej-game/src/ui/dialogue.rs) | 빈 `dialogue_ui_plugin` | 대화 UI 자리 | 미등록·미구현 |

## 3. UI 트리와 카메라

### 3.1 레이아웃 생성

`setup_ui_layout_system`은 Startup 체인에서 Map01 데이터와 맵 렌더링보다 먼저 실행된다. 한 번 생성된 UI 트리는 맵 전환 대상인 `MapEntity`가 아니므로 게임 동안 유지된다.

```mermaid
sequenceDiagram
    participant Startup as Startup
    participant Layout as setup_ui_layout_system
    participant UiCam as UI Camera
    participant Tree as UI Entity Tree
    participant Map as setup_map_system
    participant MainCam as Main Camera

    Startup->>Layout: UI 설정
    Layout->>UiCam: order 1, IsDefaultUiCamera 생성
    Layout->>Tree: 좌/우 UI 노드 생성
    Startup->>Map: 맵 렌더링 설정
    Map->>MainCam: 맵 카메라 생성
```

UI 카메라는 `order = 1`, `clear_color = None`이며 `IsDefaultUiCamera` 마커가 있다. Transform Z를 5000으로 두어 UI 카메라가 월드 스프라이트를 함께 보지 않도록 한 구현상 우회가 들어 있다.

메인 카메라는 맵을 렌더링하고 플레이어를 즉시 추적한다. `PostUpdate`의 `update_camera_viewport`가 UI 레이아웃 결과를 읽어 맵 카메라 출력 영역을 `MapViewMarker` 사각형에 맞춘다.

```mermaid
flowchart LR
    UINODE["MapViewMarker<br/>ComputedNode + UiGlobalTransform"] --> VIEWPORT["update_camera_viewport"]
    WINDOW["Window physical size"] --> VIEWPORT
    VIEWPORT --> CLAMP["좌상단/크기를 렌더 타겟 안으로 clamp"]
    CLAMP --> CAMERA["MainCamera.viewport"]
    PLAYER["Player Transform"] --> FOLLOW["camera_follow_player_system"]
    FOLLOW --> CAMERA
```

창 크기 또는 UI 계산 결과가 바뀌면 viewport를 다시 계산한다. 플레이어 추적은 카메라의 X/Y Transform을 플레이어 위치와 동일하게 만들며 보간은 없다.

## 4. 버튼 입력 구조

### 4.1 데이터 모델

```mermaid
classDiagram
    class ButtonAction {
        Look
        Talk
        Search
        Action
        Inventory
        System
    }
    class InputButton {
        ButtonAction action
    }
    class UiActionQueue {
        Vec actions
    }

    InputButton --> ButtonAction
    UiActionQueue o-- ButtonAction
```

각 Bevy `Button` 엔티티에는 `InputButton { action }`이 붙는다. `Changed<Interaction>`을 보는 `input_ui_system`이 눌림/호버/기본 배경색을 바꾸고 눌림 시 `UiActionQueue`에 액션을 추가한다.

### 4.2 클릭에서 게임 로직까지

```mermaid
sequenceDiagram
    participant User as 사용자
    participant Button as Bevy Button
    participant InputUi as input_ui_system Update
    participant Queue as UiActionQueue
    participant Trigger as handle_map_triggers_exclusive PreUpdate
    participant Script as CurrentMapScript

    User->>Button: 클릭
    Button->>InputUi: Interaction::Pressed
    InputUi->>Queue: ButtonAction push
    Note over Queue,Trigger: 정상 스케줄 순서상 다음 프레임까지 보관
    Trigger->>Queue: drain all
    alt 액션/보다/대화/탐색
        Trigger->>Script: 현재 FocusCache에 맞으면 실행
    else 인벤
        Trigger->>Trigger: ConsoleLog에 토글 메시지만 추가
    else 설정
        Trigger->>Trigger: ActionLog에 설정 예정 메시지만 추가
    end
```

### 4.3 버튼별 실제 연결

| 표시 | `ButtonAction` | 현재 실제 결과 | 완성도 |
|---|---|---|---|
| 액션 | `Action` | 포커스 종류에 따라 Talk/Search/Read/Action/Open 실행 | 연결됨 |
| 보다 | `Look` | 현재 포커스가 `Look`일 때 Read 실행 | 연결됨 |
| 대화 | `Talk` | 현재 포커스가 `Talk`일 때 `hello` 전송 | 부분 연결: 대화창 없음 |
| 탐색 | `Search` | 현재 포커스가 `Search`일 때 Search 실행 | 연결됨 |
| 인벤 | `Inventory` | 우측 로그에 `System: Inventory toggled (UI)` 추가 | **오버레이 토글 안 됨** |
| 설정 | `System` | 좌측 로그에 `System: Settings menu (UI)` 추가 | **설정 화면 없음** |

한 프레임에 큐에 들어온 액션은 종류별 `bool`로 합쳐진다. 같은 버튼의 복수 클릭 횟수는 보존되지 않는다. Talk/Search/Look은 `else if` 체인이므로 여러 전용 액션이 동시에 큐에 있으면 Talk → Search → Look 순서로 하나만 시도한다. 범용 Action은 전용 액션보다 먼저 처리된다.

## 5. 두 로그의 역할

```mermaid
flowchart LR
    MAPSCRIPT["MapScript"] --> CONSOLE["ConsoleLog<br/>오른쪽"]
    MAPSCRIPT --> ACTIONLOG["ActionLog<br/>왼쪽 위"]
    TALK["NPC 응답"] --> CONSOLE
    BUTTON["UI 인벤 알림"] --> CONSOLE
    SYSTEMBTN["UI 설정 알림"] --> ACTIONLOG
    TEST["L 키 테스트"] --> CONSOLE
    TEST --> ACTIONLOG

    CONSOLE --> USERRESULT["사용자 액션 결과<br/>이벤트 메시지"]
    ACTIONLOG --> AUTOEVENT["독백·진입 이벤트<br/>튜토리얼 도움말"]
```

일반적인 구분은 다음과 같다.

| 로그 | 화면 위치 | 주 용도 | 기본 자동 스크롤 |
|---|---|---|---|
| `ConsoleLog` | 오른쪽 상단 80% | 사용자 액션 결과, Read/Search/Open 메시지, NPC 응답 | 있음 |
| `ActionLog` | 왼쪽 상단 20% | On 이벤트 독백, 도움말, 시스템 서사 | 없음 |

MapScript가 이 구분을 강제받는 것은 아니다. 일부 초기 로드 메시지나 독백은 서로 다른 로그에 섞여 있으며, 둘 다 같은 `LogData` 구조를 감싼 얇은 리소스다.

## 6. 로그 데이터 모델

```mermaid
classDiagram
    class LogData {
        Vec messages
        f32 scroll_offset
        Option auto_scroll_delay
        u64 total_pushed
        add_message()
        add_styled_message()
        clear()
    }
    class ConsoleMessage {
        Vec sections
    }
    class ConsoleSection {
        String text
        LogColorType color_type
        Option color
    }
    class LogColorType {
        Normal
        Monolog
        Event
        Help
    }
    class ConsoleLog
    class ActionLog

    ConsoleLog *-- LogData
    ActionLog *-- LogData
    LogData "1" *-- "many" ConsoleMessage
    ConsoleMessage "1" *-- "many" ConsoleSection
    ConsoleSection --> LogColorType
```

### 6.1 저장과 제한

- 메시지는 최대 100개를 유지한다. 101번째를 넣으면 맨 앞 메시지 하나를 제거한다.
- `total_pushed`는 앞 메시지 삭제나 `clear()`와 관계없이 단조 증가한다.
- 한 메시지는 여러 `ConsoleSection`을 가져 서로 다른 색상으로 이어 붙일 수 있다.
- 섹션에 명시 색상이 있으면 테마 색상보다 우선한다.
- `scroll_offset` 필드는 현재 스크롤 구현에서 사용하지 않는다. 실제 위치는 UI 컨테이너 `Node.top`에 기록한다.

### 6.2 색상

| `LogColorType` | 팔레트 필드 | 대표 용도 |
|---|---|---|
| `Normal` | `text_normal` | 일반 콘솔 문장 |
| `Monolog` | `text_monolog` | 독백과 ActionLog 일반 메시지 |
| `Event` | `text_event` | 조사/문/시스템 알림 |
| `Help` | `text_help` | 튜토리얼과 도움말 |

`ScreenColorMask`의 팔레트가 바뀌면 기존 로그 행까지 전체 재생성해 새 색을 적용한다.

## 7. 증분 로그 렌더링

로그 데이터와 Bevy UI 엔티티는 분리되어 있다. 각 스크롤 컨테이너의 `LogRenderState.last_total`이 마지막으로 반영한 누적 메시지 번호를 기억한다.

```mermaid
flowchart TD
    CHANGE{Log 또는 ScreenColor 변경?} -->|아니오| SKIP["UI 갱신 생략"]
    CHANGE -->|예| REASON{팔레트 변경?}
    REASON -->|예| DESPAWN["기존 메시지 행 전부 despawn"]
    DESPAWN --> ALL["현재 최대 100개 메시지 전체 spawn"]
    REASON -->|아니오| COUNT["total_pushed - last_total"]
    COUNT --> APPEND["뒤쪽 새 메시지만 spawn"]
    APPEND --> EXCESS["100개 cap으로 밀린 앞 UI 행 제거"]
    ALL --> SAVE["last_total 갱신"]
    EXCESS --> SAVE
```

각 `ConsoleMessage`는 폭 100%, 자동 높이, 줄바꿈 가능한 Row 노드 하나가 되고, 그 아래에 섹션별 `Text` 엔티티가 생긴다. 폰트는 `fonts/NotoSansKR-Regular.ttf`, 크기는 16 px이다.

`clear()`는 데이터 메시지를 비우며 다음 UI 갱신에서 기존 행이 초과분으로 제거된다. `total_pushed`는 리셋하지 않기 때문에 이후 새 메시지의 증분 번호가 계속 이어진다.

## 8. 로그 스크롤

### 8.1 수동 스크롤

```mermaid
flowchart LR
    PAGE["PageUp / PageDown held"] --> DELTA["프레임당 ±20 px"]
    CHILDREN["자식 ComputedNode 높이 합"] --> MAX["max_scroll 계산"]
    VIEW["Viewport 높이"] --> MAX
    DELTA --> TOP["Node.top 변경"]
    MAX --> CLAMP["0 .. -max_scroll clamp"]
    TOP --> CLAMP
```

PageUp/PageDown은 `just_pressed`가 아니라 `pressed`를 사용하므로 누르는 동안 매 프레임 움직인다. ConsoleLog와 ActionLog가 같은 키를 공유하고 호버/포커스 판정이 없어 **두 로그가 동시에 스크롤**된다. 마우스 휠 스크롤은 없다.

### 8.2 자동 스크롤

ConsoleLog에 메시지를 추가하면 `auto_scroll_delay = Some(2)`가 된다. 두 번의 시스템 실행을 기다린 뒤 UI 레이아웃 높이를 계산해 맨 아래로 이동한다. UI 엔티티가 실제로 만들어지고 높이가 계산될 시간을 주기 위한 지연이다.

```mermaid
sequenceDiagram
    participant Data as ConsoleLog
    participant Render as console_update_system
    participant Layout as Bevy UI Layout
    participant Auto as console_auto_scroll_system

    Data->>Data: 메시지 추가, delay = 2
    Render->>Render: Text 행 spawn
    Auto->>Data: delay 2 → 1
    Layout->>Layout: 새 행 높이 계산
    Auto->>Data: delay 1 → 0
    Auto->>Auto: 다음 실행에서 max_scroll 계산
    Auto->>Auto: Node.top = -max_scroll
```

ActionLog도 자동 스크롤 시스템은 등록되어 있지만 `add_message` 계열이 auto-scroll을 false로 넣으므로 보통 delay가 설정되지 않는다.

## 9. 상태 패널

`status_update_system`은 플레이어의 `PlayerParameter`가 변경된 경우에 이름, HP, MP를 갱신한다.

```mermaid
flowchart LR
    PLAYER["Player.name"] --> STATUSSYS["status_update_system"]
    PARAM["PlayerParameter<br/>hp, mp"] --> STATUSSYS
    STATUSSYS --> NAME["StatusTextName"]
    STATUSSYS --> HP["StatusTextHp"]
    STATUSSYS --> MP["StatusTextMp"]
```

초기 플레이어 스폰 때 새 `PlayerParameter`가 변경으로 인식되어 초기 `Player`, `HP: 100`, `MP: 50`이 표시된다. 이후 쿼리 필터가 `Changed<PlayerParameter>`이므로 `Player.name`만 바뀌고 파라미터가 바뀌지 않으면 이름 텍스트가 즉시 갱신되지 않는다. Gold와 능력치는 상태 패널에 표시하지 않는다.

## 10. 인벤토리 데이터 모델

```mermaid
classDiagram
    class Item {
        u32 item_id
        u32 aux1
        u32 aux2
    }
    class Inventory {
        Vec items
        add_item(Item)
        remove_item(index)
        has_item(id)
        remove_item_by_id(id)
    }
    class ItemRegistry {
        Map items
        register(id, name, description)
        get_name(id)
        get_description(id)
    }
    class ItemInfo {
        String name
        String description
    }
    class Player

    Player "1" *-- "1" Inventory
    Inventory "1" o-- "many" Item
    ItemRegistry "1" o-- "many" ItemInfo
    Item ..> ItemRegistry : item_id로 표시 정보 조회
```

`Inventory`는 단순 `Vec<Item>`이다.

- 같은 `item_id`를 여러 번 넣을 수 있다.
- 스택 병합이나 수량 규칙은 없다.
- `has_item`과 `remove_item_by_id`는 `aux1/aux2`를 무시하고 ID만 비교한다.
- `remove_item_by_id`는 첫 항목 하나만 제거한다.
- `aux1`, `aux2`는 현재 게임 진행 로직에서 실질적으로 사용하지 않는다.

## 11. 인벤토리 변경 큐

```mermaid
flowchart LR
    MAPSEARCH["MapScript Search"] --> QUEUE["InventoryActionQueue"]
    QUEUE --> ACTION{InventoryAction}
    ACTION -->|AddItem| ADD["Inventory.add_item"]
    ACTION -->|RemoveItem| REMOVE["첫 ID 항목 제거"]
    ACTION -->|UseItem| USE["ID별 하드코딩 효과"]
    ACTION -->|Clear| CLEAR["items.clear"]
    ADD --> STDERR["eprintln 로그"]
    REMOVE --> STDERR
    USE --> STDERR
    CLEAR --> STDERR
```

| 액션 | 소비 로직 | 현재 생산자 |
|---|---|---|
| `AddItem(Item)` | 목록 끝에 추가 | Map01/Map02 Search |
| `RemoveItem(id)` | 첫 일치 항목 제거 | 현재 호출 없음 |
| `UseItem(id)` | ID 2 제거, ID 1 설명, 그 외 무효 | 현재 호출 없음 |
| `Clear` | 전체 제거 | 현재 호출 없음 |

도움맨2의 열쇠 교환과 Map01 전환 직전 아이템 제거는 이 큐를 거치지 않고 `Inventory`를 직접 수정한다. 따라서 모든 인벤토리 변경이 하나의 이벤트 경로로 통일된 상태는 아니다.

플레이어 엔티티가 없을 때도 큐는 먼저 `drain(..)`되므로 해당 액션은 재시도 없이 사라진다.

## 12. 인벤토리 오버레이

### 12.1 실제 토글 경로

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open: I just_pressed
    Open --> Closed: I just_pressed
    Closed --> Closed: UI 인벤 버튼
    Open --> Open: Inventory 내용 변경
```

`inventory_ui_system`은 오직 키보드 `I`를 본다. UI의 `인벤` 버튼이 넣는 `ButtonAction::Inventory`는 이 시스템에 전달되지 않고 로그 메시지만 남긴다.

### 12.2 표시 내용

오버레이는 화면 오른쪽 위에서 20 px 떨어진 250 px 폭의 절대 위치 패널이다.

1. 제목 “인벤토리”
2. 구분선
3. 아이템마다 `- 이름`과 작은 설명
4. 비어 있으면 “비어 있음”
5. 플레이어가 없으면 오류 문구
6. 하단 `[I] 닫기` 안내

아이템 이름/설명은 열 때 `ItemRegistry`에서 조회한다. UI 안에는 선택, 사용, 버리기, 정렬, 수량 표시 버튼이 없다.

### 12.3 스냅샷 특성

패널은 열 때 현재 `Inventory`를 읽어 Text 엔티티를 한 번 만든다. 열린 뒤 `Changed<Inventory>`를 관찰하거나 목록을 다시 그리는 시스템이 없으므로 아이템이 추가/삭제되어도 열린 화면은 갱신되지 않는다. 닫았다 다시 열어야 최신 목록을 본다.

`inventory_system`과 `inventory_ui_system`은 둘 다 `Update`에 있지만 명시적으로 체인되지 않았다. 같은 프레임에 아이템 큐 처리와 `I` 열기가 겹치면 읽기/쓰기 충돌 때문에 직렬 실행되더라도 어느 쪽이 먼저인지는 코드에서 보장하지 않는다.

## 13. 아이템 ID 의미의 현재 불일치

같은 ID가 서로 다른 파일에서 다른 물건으로 해석된다.

| ID | `ItemRegistry` 표시 | Map01 로직 | Map02 로직 | `UseItem` 로직 |
|---:|---|---|---|---|
| 1 | 낡은 열쇠 | 의문의 열쇠 | 사용 안 함 | 낡은 열쇠 확인 |
| 2 | 치유 물약 | 내 방 열쇠 | TV 리모콘 | 치유 물약으로 간주해 아이템 제거 |
| 3 | 지도 | 사용 안 함 | 사용 안 함 | 기본 무효 |
| 101 | 알 수 없는 조각 | 사용 안 함 | 사용 안 함 | 기본 무효 |

```mermaid
flowchart TD
    ID2["item_id = 2"] --> REG["UI: 치유 물약"]
    ID2 --> MAP1["Map01: 내 방 열쇠"]
    ID2 --> MAP2["Map02: TV 리모콘"]
    ID2 --> USE["UseItem: 물약으로 소비"]
```

따라서 현재 인벤토리 UI가 보여 주는 이름은 서사와 실제 조건을 오해하게 만들 수 있다. `UseItem(2)` 생산자는 없어서 정상 플레이에서 열쇠가 물약으로 사라지지는 않지만, 향후 사용 버튼을 단순 연결하면 진행 아이템을 소모할 수 있다. 또한 “체력을 회복했다”는 로그만 출력하고 `PlayerParameter.hp`는 실제로 변경하지 않는다.

## 14. UI와 게임 상태의 관계

`GameState`에는 `Dialogue`, `Inventory`, `Paused`가 정의되어 있으나 앱에 `init_state`/`insert_state`로 등록되지 않았고 시스템에 `run_if(in_state(...))`도 없다.

```mermaid
flowchart LR
    INVUI["InventoryUiRoot 존재"] -.->|상태 전환 없음| GAME["게임 시스템 계속 실행"]
    DIALOGUE["대화 액션"] -.->|상태 전환 없음| GAME
    GAME --> MOVE["player_input_system"]
    GAME --> FOCUS["focus_detection_system"]
    GAME --> TRIGGER["handle_map_triggers_exclusive"]
```

그 결과 인벤토리 오버레이가 열려 있어도 플레이어 이동, On/Time 이벤트, 포커스, 액션 입력이 계속 처리된다. UI는 현재 모달 화면이 아니라 월드 위에 얹는 표시 계층이다.

## 15. 등록된 UI 시스템

```mermaid
flowchart TB
    STARTUP["Startup"] --> LAYOUT["setup_ui_layout_system"]

    UPDATE["Update"] --> INVLOGIC["inventory_system"]
    UPDATE --> INVUI["inventory_ui_system"]
    UPDATE --> CUPDATE["console_update_system"]
    UPDATE --> AUPDATE["action_log_update_system"]
    UPDATE --> CSCROLL["console_scroll_system"]
    UPDATE --> ASCROLL["action_log_scroll_system"]
    UPDATE --> CAUTO["console_auto_scroll_system"]
    UPDATE --> AAUTO["action_log_auto_scroll_system"]
    UPDATE --> STATUS["status_update_system"]
    UPDATE --> INPUTUI["input_ui_system"]

    POST["PostUpdate"] --> VIEWPORT["update_camera_viewport"]
```

같은 `Update` 튜플의 시스템들은 `.chain()`으로 순서를 고정하지 않았다. Bevy는 데이터 접근 충돌에 따라 필요한 직렬화는 하지만 “인벤토리 변경 후 UI 갱신” 같은 업무 순서는 별도로 보장하지 않는다.

## 16. 현재 구현과 미완성 경계

### 현재 동작

- 좌우 분할 UI와 맵 전용 카메라 viewport
- ActionLog/ConsoleLog의 테마 색상 렌더링
- 최대 100개 로그와 증분 추가
- PageUp/PageDown 스크롤
- ConsoleLog 지연 자동 스크롤
- 이름/HP/MP 상태 표시
- 네 개 게임 액션 버튼
- `I` 키 인벤토리 목록 오버레이
- 큐 기반 아이템 추가와 기본 변경 연산

### 부분 연결

- `대화`: 고정 `hello` 응답만 출력, 대화창/텍스트 입력 없음
- `인벤`: 버튼은 로그만, 키보드 `I`만 실제 토글
- 인벤토리 오버레이: 읽기 전용 스냅샷이며 열린 상태의 실시간 갱신 없음
- `UseItem`: 내부 분기는 있지만 호출 UI가 없고 HP 실제 변경도 없음
- 상태 패널: `PlayerParameter` 변경 때만 이름도 함께 갱신

### 미구현 또는 미등록

- 설정 화면
- 대화 UI와 IME 입력
- 인벤토리 선택/사용/버리기/장비
- `GameState` 기반 모달/일시정지
- 마우스 휠과 호버 대상별 로그 스크롤
- 아이템 스택/수량/정렬
- 일관된 아이템 ID 카탈로그
- UI 버튼과 키보드 동작의 단일 디스패치 경로

## 17. 변경 시 함께 확인할 연결점

```mermaid
flowchart LR
    BUTTONCHANGE["버튼 기능 변경"] --> LAYOUT["ui/layout.rs"]
    BUTTONCHANGE --> INPUT["ui/input.rs"]
    BUTTONCHANGE --> TRIGGER["maps/mod.rs"]

    INVCHANGE["인벤토리 기능 변경"] --> ITEMS["components/items.rs"]
    INVCHANGE --> SYSTEM["systems/inventory.rs"]
    INVCHANGE --> INVUI["ui/inventory.rs"]
    INVCHANGE --> REGISTRY["item_registry.rs"]
    INVCHANGE --> MAPS["map01/map02 스크립트"]

    LOGCHANGE["로그 변경"] --> DATA["ui/console.rs LogData"]
    LOGCHANGE --> RENDER["증분 렌더 상태"]
    LOGCHANGE --> SCROLL["수동/자동 스크롤"]
    LOGCHANGE --> THEME["ScreenColor palette"]
```

특히 인벤토리는 데이터, 큐, 표시 레지스트리, 맵별 진행 조건이 서로 다른 파일에 나뉘어 있다. 아이템 ID나 사용 규칙을 바꿀 때 한 파일만 수정하면 UI 이름, 문 열기 조건, 대화 퀘스트, 사용 효과가 서로 어긋날 수 있다.
