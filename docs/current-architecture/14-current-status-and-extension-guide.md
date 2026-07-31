# 현재 상태와 확장 가이드

## 1. 이 문서의 관점

이 문서는 “파일이 있는가”가 아니라 “현재 게임 실행 경로에서 끝까지 동작하는가”를 기준으로 기능을 분류한다. 미래 설계와 현재 구현을 혼동하지 않기 위한 체크리스트이기도 하다.

## 2. 현재 실행 경로 요약

```mermaid
flowchart TD
    Start["게임 시작"] --> LoadAssets["타일 BMP + 폰트"]
    LoadAssets --> Map01["Map01Script.on_load"]
    Map01 --> Spawn["타일·플레이어·NPC 스폰"]
    Spawn --> Loop["게임 루프"]
    Loop --> Move["방향키 이동"]
    Loop --> Focus["전방 포커스"]
    Loop --> Event["Search/Look/Talk/Action/Open"]
    Loop --> UI["로그·상태·인벤토리"]
    Loop --> ProcessMap["15×15 타일 ProcessMap"]
    Loop --> NpcLos["NPC Bresenham 3-ray"]
    ProcessMap --> Shadow["가시 캐스터 그림자"]
    NpcLos --> NpcDisplay["NPC 가시성·단계 밝기"]
    Loop --> Save["F5 저장"]
    Loop --> Load["F6 로드 예약"]
    Event --> TransitionRequest["맵 전환 예약"]
    Load --> TransitionRequest
    TransitionRequest -. 처리기 미등록 .-> Blocked["현재 맵 유지"]
```

## 3. 기능 상태표

### 실행 경로에 포함됨

| 영역 | 현재 동작 |
|---|---|
| 앱 시작 | 네이티브/웹 Bevy App 구성, 800×600 기본 창 |
| 초기 자산 | `tiles1bit.bmp` 내장 디코딩, Noto Sans KR AssetServer 로드 |
| 초기 맵 | Rust 코드의 Map01 WideString, 이벤트, NPC 로드 |
| 타일 렌더 | Sprite rect, 색상 폴백, 색상 마스크, Z 레이어 |
| 플레이어 | 중앙 스폰, 방향키 픽셀 이동, 슬라이딩 충돌, 타일 좌표 추적 |
| NPC | 배치, 점유 충돌, Bresenham 3-ray 가시성, 0/1/2/3단계 밝기, 프레임 애니메이션 |
| 카메라 | 플레이어 즉시 추적, UI MapView에 viewport 제한 |
| 타일 표시 영역 | 플레이어 기준 고정 15×15 `ProcessMap`으로 맵 타일만 숨김/표시 |
| 그림자 | `ProcessMap` 안의 가시 차폐 타일만 투영하고 캐스터별 Entity·Mesh 재사용 |
| 포커스 | NPC/문/Search/Read/Action 우선순위 탐지와 테두리 표시 |
| 맵 이벤트 | On, Time, Open, Search, Read, Action 처리 |
| 대화 | 전방 NPC 선택 후 `MapScript::on_talk`에 고정 `hello` 전달 |
| 인벤토리 | 아이템 큐 Add/Remove/Use/Clear, I 키 목록 오버레이 |
| 로그 UI | ActionLog와 ConsoleLog의 증분 렌더·스크롤 |
| 저장 | F5로 `MapData.map_id`, 위치, 방향, 인벤토리, 플래그 JSON 기록; 현재 코드 기반 Map01의 ID는 설정되지 않아 `0` |

### 구현 일부가 있지만 실행 경로가 끊김

| 영역 | 존재하는 코드 | 끊긴 지점 |
|---|---|---|
| 맵 전환 | `MapTransition`, `map_transition_system`, Map01 예약 | 처리 시스템 미등록, MapScript 교체 없음 |
| 로드 | F6 JSON 파싱, 플래그 복원, 위치 예약, LoadedGameData | 맵 전환 미동작, 스탯 전체 복원 미완성 |
| Map02/Map03 | MapScript 구현과 맵 데이터 | 현재 Map01에서 실제 교체 경로 없음 |
| JSON 맵 | `map_loader`, 검증 함수, `map02.json` | 코드 기반 MapScript와 통합되지 않음 |
| 오브젝트 시트 | `object_sheet_loader` | Startup에 등록되지 않고 렌더러가 사용하지 않음 |
| GameState | 상태 enum | App에 `init_state` 및 실행 조건 없음 |
| DialogueState | 대화 대상·입력 문자열 | Resource/시스템/UI 미등록 |
| 함수형 talk_data | 키워드 응답 함수 | 현재 `MapScript::on_talk` 경로에서 호출하지 않음 |

### 골격 또는 플레이스홀더

| 파일/기능 | 현재 내용 |
|---|---|
| `systems/action_system.rs` | 직접 트리거 방식으로 이동했다는 주석 1줄 |
| `ui/dialogue.rs` | 대화 UI 예정 주석 수준 |
| `map_loader::load_map_system` | AssetServer 비동기 로딩 예정 골격 |
| `ActiveEvents` | 타입과 CRUD만 있고 현재 소비자 없음 |
| `PlayerAbility` | 스폰되지만 규칙이 읽지 않음 |
| 인벤토리 선택/장착 | 목록 표시만 있고 Z 키/선택 상태 없음 |
| 설정 버튼 | 도움 로그만 남김 |

## 4. 가장 큰 구조적 경계

### 맵의 두 소스

```mermaid
flowchart TD
    RuntimePath["현재 런타임 경로"] --> CodeMap["maps/mapNN.rs"]
    CodeMap --> Script["MapScript.on_load"]
    Script --> MapData

    ConversionPath["변환/실험 경로"] --> Pascal["assets/maps/*.pas"]
    Pascal --> Python["tools/convert*.py"]
    Python --> Json["assets/maps/*.json"]
    Json --> Loader["systems/map_loader"]
    Loader -. 전환 시스템 미등록 .-> MapData
```

두 경로를 계속 병렬 유지하면 타일, 이벤트, NPC, 맵 ID가 서로 달라질 가능성이 높다. 새 맵을 대량 포팅하기 전에 하나를 권위 있는 데이터 소스로 정해야 한다.

### 대화의 두 방식

```mermaid
flowchart LR
    Current["CurrentMapScript.on_talk"] --> FixedInput["현재 hello 문자열"]
    Legacy["resources::talk_data"] --> Keyword["키워드 함수 분기"]
    Planned["DialogueState + UI"] --> FreeText["사용자 자유 입력"]

    FixedInput -. 통합 필요 .-> FreeText
    Keyword -. 채택 또는 제거 결정 .-> FreeText
```

## 5. 권장 확장 순서

```mermaid
flowchart TD
    A["1. 맵 전환 수직 슬라이스"] --> B["2. Map01→Map02 자동 테스트"]
    B --> C["3. 저장/로드를 전환 흐름에 결합"]
    C --> D["4. GameState와 일시정지/대화 상태"]
    D --> E["5. 대화 입력 UI와 키워드"]
    E --> F["6. 인벤토리 선택/장착"]
    F --> G["7. 나머지 맵 데이터 포팅"]
    G --> H["8. 렌더·성능 최적화"]
```

### 1단계: 맵 전환 수직 슬라이스

완료 조건:

- Map01 이벤트가 Map02 전환을 예약한다.
- 한 곳의 전환 처리기가 현재 스크립트 `on_unload`를 호출한다.
- 맵 종속 Entity를 제거한다.
- 맵 ID로 새 `MapScript`를 만들고 `on_load`를 호출한다.
- `MapData.map_id`가 실제 맵과 일치한다.
- 플레이어의 TilePosition과 Transform을 유효한 좌표로 함께 이동한다.
- `LastTriggerTile`, `FocusCache`, 필요한 `TimeEvents`를 초기화한다.
- Map02 타일, 이벤트, NPC가 다시 렌더링된다.

```mermaid
sequenceDiagram
    participant Old as CurrentMapScript
    participant T as TransitionCoordinator
    participant E as Map Entities
    participant New as New MapScript
    participant D as MapData
    participant P as Player

    T->>Old: on_unload
    T->>E: despawn MapEntity
    T->>New: factory(map_id)
    T->>New: on_load(World)
    New->>D: 새 맵 데이터
    T->>P: 유효 위치와 Transform 적용
    T->>E: 타일·NPC 재생성
    T->>T: 포커스/On 타일/시간 상태 정리
```

### 2단계: 자동 테스트 기준선

현재 `cargo test --all-targets`에는 17개 테스트가 있으며 모두 통과한다. 타일 투과성, `ProcessMap`, NPC LOS/밝기, 그림자 형상·재사용은 단위/ECS 테스트가 생겼고, 나머지 게임 흐름은 계속 기준선을 추가해야 한다.

| 테스트 | 검증 내용 | 현재 상태 |
|---|---|---|
| 타일 시야/그림자 속성 | 투과성과 `casts_shadow`의 역관계, 문·창 대표 ID | 있음 |
| `ProcessMap` | 단독 벽 우회, 대각선 연결, 15×15 창과 왼쪽 보정 경계, 불필요한 재계산 방지 | 있음 |
| NPC LOS·밝기 | 벽/창문형 문 ray, 3-ray count, 1/3·2/3·전체 색상 | 있음 |
| 그림자 | 투영 정점, 숨은 캐스터 무할당, 이동 중 Mesh 재사용 | 있음 |
| 좌표 변환 | Tile ↔ World 왕복과 맵 경계 | 추가 필요 |
| 포커스 우선순위 | NPC > Door > Search > Read > Action | 추가 필요 |
| 인벤토리 큐 | Add/Remove/Use/Clear 결과 | 추가 필요 |
| Map01 이벤트 | 열쇠 획득, 플래그, 문 토글 | 추가 필요 |
| 맵 전환 | Map01→Map02 후 map_id, 위치, Entity, Script 상태 | 추가 필요 |
| 저장 round-trip | SaveData 직렬화 후 동일 데이터 복원 | 추가 필요 |

### 3단계: GameState 도입

현재 모든 등록 시스템은 상태와 무관하게 실행된다. 상태를 실제로 도입한다면 다음처럼 실행 정책을 먼저 정한다.

```mermaid
stateDiagram-v2
    [*] --> InGame
    InGame --> Dialogue: Talk 시작
    Dialogue --> InGame: 종료/이동
    InGame --> Inventory: I 또는 UI 버튼
    Inventory --> InGame: 닫기
    InGame --> Paused: 설정/ESC 정책
    Paused --> InGame: 재개
```

| 상태 | 이동 | 포커스 | 맵 이벤트 | 시야/렌더 | UI 입력 |
|---|---:|---:|---:|---:|---:|
| InGame | 실행 | 실행 | 실행 | 실행 | 실행 |
| Dialogue | 중지 또는 제한 | 고정 | 대화만 | 실행 | 텍스트 입력 |
| Inventory | 중지 권장 | 중지 | 중지 | 실행 | 인벤토리 조작 |
| Paused | 중지 | 중지 | 시간 정지 | 표시만 | 메뉴 조작 |

## 6. 새 맵 추가 절차

현재 코드 기반 방식을 유지한다는 가정의 절차다.

1. `maps/mapNN.rs`에 `MapNNScript`를 만든다.
2. WideString 타일, 이벤트, NPC 배열을 정의한다.
3. `on_load`에서 `MapData.map_id`, width, height, tiles, events, npcs를 모두 설정한다.
4. `on_event`에 EventType/ID별 규칙을 작성한다.
5. `on_talk`에 NPC ID별 응답을 작성한다.
6. 맵 팩토리에 ID→스크립트 매핑을 추가한다.
7. 유효한 진입/복귀 좌표를 등록한다.
8. 모든 이벤트와 NPC 좌표가 범위 안인지 테스트한다.
9. 전환 왕복 테스트를 추가한다.

```mermaid
flowchart LR
    Data["타일·이벤트·NPC"] --> Script["MapNNScript"]
    Script --> Factory["Map ID Factory"]
    Factory --> Transition["Transition Coordinator"]
    Transition --> Test["왕복 테스트"]
```

## 7. 새 상호작용 추가 절차

1. 기존 `FocusType`과 `EventType`으로 표현 가능한지 확인한다.
2. 타겟 타일에 해당 `MapEvent`를 배치한다.
3. 포커스 우선순위에서 다른 타입과 충돌하는지 확인한다.
4. `handle_map_triggers_exclusive`의 키/버튼 매핑을 확인한다.
5. 맵 스크립트 `on_event`에서 ID를 처리한다.
6. 데이터 변경은 Resource/Queue를 통해 표현한다.
7. 로그 출력과 시각 변화가 모두 필요한지 결정한다.
8. Query/Action을 분리해 테스트 가능한 함수로 만든다.

## 8. 새 Resource 또는 Component 추가 절차

```mermaid
flowchart TD
    Need{"공유 범위"}
    Need -->|Entity별| Component
    Need -->|World 하나| Resource
    Component --> Archetype["부착 Entity 조합 정의"]
    Resource --> Init["삽입·제거 시점 정의"]
    Archetype --> RW["읽기/쓰기 시스템 기록"]
    Init --> RW
    RW --> Order["순서·변경 감지·저장 여부 결정"]
```

## 9. 품질 상태

2026-07-31 로컬 점검 기준:

- `cargo test --all-targets`: 17개 통과, dead-code 경고 2종 존재
- `cargo fmt --all -- --check`: 일부 파일 포맷 차이로 실패
- `cargo clippy --all-targets -- -D warnings`: dead code, 복잡도, 스타일 등을 포함한 다수 진단으로 실패
- GitHub Pages 배포 워크플로: 현재 main 커밋에 대한 최근 배포 성공 기록 존재

따라서 “빌드된다”와 “회귀가 검증된다”를 구분해야 한다. 현재는 전자에 가깝다.

## 10. 리팩터링 우선순위

| 우선순위 | 항목 | 이유 |
|---:|---|---|
| 1 | 맵 데이터/스크립트/전환 통합 | 진행 차단과 저장/로드 차단을 동시에 해결 |
| 2 | 나머지 SystemSet과 순서 명시 | 시야·NPC·그림자 체인은 명시됨; 포커스와 타일 광역 갱신 등 다른 Update 그룹의 관계는 남음 |
| 3 | 자동 테스트 도입 | 포팅 중 원작 규칙 회귀 방지 |
| 4 | 대화 방식 통합 | 세 개의 부분 구현을 하나의 사용자 흐름으로 결합 |
| 5 | UI 버튼과 키보드 동작 통일 | Inventory/System 버튼의 현재 불완전한 동작 개선 |
| 6 | 로그 계층 통일 | 사용자 메시지와 개발 로그 분리 |
| 7 | 렌더 Entity 갱신 최적화 | MapData 작은 변경의 전체 순회 비용 절감 |

## 11. 완료 정의 템플릿

새 기능을 완료로 표시하려면 다음 네 층을 모두 확인한다.

```mermaid
flowchart LR
    Data["Data\n타입·리소스"] --> Logic["Logic\n시스템·규칙"]
    Logic --> Wiring["Wiring\nGamePlugin 등록·순서"]
    Wiring --> Verification["Verification\n테스트·실행 확인"]
```

- 데이터 구조만 존재하면 완료가 아니다.
- 함수가 존재해도 `GamePlugin` 또는 호출 체인에 연결되지 않으면 완료가 아니다.
- 로그가 출력되어도 World 데이터와 화면 결과가 맞는지 검증해야 한다.
- 문서 체크박스는 코드와 테스트가 일치한 뒤 변경한다.
