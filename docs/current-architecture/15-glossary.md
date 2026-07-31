# 용어집

## 1. Bevy/ECS 용어

| 용어 | 이 프로젝트에서의 의미 | 예 |
|---|---|---|
| App | 플러그인과 스케줄을 소유하는 Bevy 애플리케이션 | `App::new()` |
| Plugin | Resource와 System을 앱에 조립하는 단위 | `GamePlugin` |
| World | 모든 Entity, Component, Resource가 들어 있는 런타임 저장소 | exclusive system의 `&mut World` |
| Entity | Component 묶음을 식별하는 ID | 플레이어, NPC, 타일, UI Node |
| Component | Entity별 데이터 또는 마커 | `Player`, `TilePosition`, `MapEntity` |
| Resource | World 전체가 공유하는 단일 상태 | `MapData`, `FocusCache` |
| System | Query/Resource를 읽고 World를 갱신하는 함수 | `player_input_system` |
| Query | Component 조합으로 Entity를 선택하는 방법 | `Query<&Transform, With<Player>>` |
| Commands | Entity/Component 구조 변경을 지연 요청하는 API | spawn, despawn, insert |
| Schedule | System이 실행되는 단계 | Startup, PreUpdate, FixedUpdate, Update |
| System Chain | 여러 System의 실행 순서를 명시적으로 고정한 구성 | 충돌 → ProcessMap → NPC LOS → NPC Sprite → 그림자 |
| Change Detection | Component/Resource가 변경되었는지 추적하는 기능 | `Ref<TilePosition>::is_changed()` |
| Exclusive System | 전체 `&mut World`를 직접 받는 시스템 | `handle_map_triggers_exclusive` |
| Marker Component | 필드는 없고 Entity 분류만 하는 Component | `MainCamera`, `MapEntity` |

```mermaid
flowchart TD
    App --> Plugin
    Plugin --> Schedule
    Schedule --> System
    System --> World
    World --> Entity
    Entity --> Component
    World --> Resource
```

## 2. 게임 도메인 용어

| 용어 | 정의 |
|---|---|
| MapData | 현재 맵의 ID, 크기, 타일, 이벤트, NPC 배치를 가진 Resource |
| TileId | 원작 BMP 시트 및 타일 속성 표를 가리키는 `u32` ID |
| TilePosition | `(x, y)` 맵 배열 좌표. Y는 아래로 증가 |
| World Position | Bevy `Transform.translation` 좌표. Y는 위로 증가 |
| MapEntity | 현재 맵에 종속되어 전환 시 제거할 Entity 마커 |
| MapScript | 맵별 초기화, 이벤트, 대화를 정의하는 trait |
| CurrentMapScript | 현재 활성 `Box<dyn MapScript>` Resource |
| EventType | On/Open/Read/Search/Action/Time 등의 이벤트 분류 |
| EventFlags | 이야기 진행 상태를 ID→bool로 저장하는 Resource |
| TimeEvents | 20Hz 게임 tick에 맞춰 나중에 실행할 이벤트 큐 |
| Focus | 플레이어가 현재 상호작용할 수 있는 전방 대상 |
| FocusCache | 대상 좌표, 타입, 이벤트 ID, NPC ID를 저장하는 Resource |
| ActionLog | 독백과 튜토리얼 중심의 좌측 상단 로그 |
| ConsoleLog | 대화와 사건 메시지 중심의 우측 로그 |
| InventoryActionQueue | 아이템 변경 요청을 모아두는 Resource 큐 |
| UiActionQueue | 버튼 클릭 요청을 다음 트리거 처리 시점까지 보관하는 큐 |
| ProcessMap | 플레이어 기준 15×15 로컬 창에서 8방향 flood-fill로 만드는 맵 타일 표시 마스크. 전파 규칙은 원작식이고 X 왼쪽 한 열은 현재 viewport에 맞춰 보정됨 |
| NPC LOS | 플레이어에서 NPC 중심·양측까지 세 Bresenham ray를 보내 실제 차폐를 판정하는 별도 시스템 |
| NpcLineOfSight | 세 NPC LOS ray 중 도달한 개수 `rays_reached` 0~3을 저장하는 Component |

## 3. 상호작용 용어

```mermaid
flowchart LR
    Look["Look"] --> Read["EventType::Read"]
    Search["Search"] --> SearchEvent["EventType::Search"]
    Talk["Talk"] --> OnTalk["MapScript::on_talk"]
    Action["Action"] --> ActionEvent["EventType::Action"]
    Open["Open"] --> OpenEvent["EventType::Open 또는 자동 문 토글"]
```

| 용어 | 현재 판정 | 현재 실행 입력 |
|---|---|---|
| Look | 전방 타일의 `Read` 이벤트 | UI ‘보다’ 또는 R, 이후 A도 가능 |
| Search | 전방 타일의 `Search` 이벤트 | UI ‘탐색’ 또는 S, 이후 A도 가능 |
| Talk | 전방 타일에 NPC 존재 | UI ‘대화’ 또는 W, 이후 A도 가능 |
| Action | 전방 타일의 `Action` 이벤트 | A/Enter/Space 또는 UI ‘액션’ |
| Open | 전방 타일 ID가 문 범위 36~43 | A/Enter/Space 또는 UI ‘액션’ |
| On | 플레이어가 이벤트 타일에 들어감 | 위치 변경 시 자동 |
| Time | 예약 tick에 도달 | 자동 |

‘Look’은 UI/게임 용어이고 데이터 `EventType`에서는 `Read`로 표현된다. 문서와 코드에서 두 이름이 함께 나오는 이유다.

## 4. 렌더링 용어

| 용어 | 정의 |
|---|---|
| TileSheet | BMP 전체 이미지 핸들과 TileId→Rect 변환 정보 |
| Sprite Rect | 전체 이미지 중 한 타일/프레임으로 사용할 픽셀 사각형 |
| Color Mask | 원작 단색 모니터 효과를 내는 Sprite 곱셈 색상 |
| Z Layer | 2D Sprite의 앞뒤 그리기 순서를 정하는 Transform Z |
| Visibility | Entity를 렌더할지 숨길지 정하는 Bevy Component |
| Bresenham Ray | 두 픽셀 좌표 사이를 정수 선분으로 따라가며 통과한 맵 타일을 검사하는 NPC LOS 방식 |
| `is_transmittable_tile` | `ProcessMap`과 NPC ray가 통과할 수 있는 타일인지 판정하는 단일 규칙 |
| `casts_shadow` | `!is_transmittable_tile(tile_id)`로 정의되는 그림자 캐스터 판정 |
| ShadowCaster | 시야 차단 타일에 붙어 재사용할 그림자 Entity ID를 보관하는 Component |
| Shadow Mesh | 플레이어에서 차폐물 반대 방향으로 뻗은 검정 사각형 메시 |
| Tier Brightness | NPC ray 수 0/1/2/3을 hidden, `floor(C×85/256)`, `floor(C×171/256)`, 원본 RGB로 바꾸는 원작식 8비트 표시 방식 |
| Viewport | 카메라 결과를 Window의 일부 픽셀 영역에만 그리는 설정 |
| Nearest Sampling | 픽셀 확대 시 보간하지 않는 이미지 샘플링 |

## 5. 상태 표기 용어

| 표현 | 의미 |
|---|---|
| 실행 경로 | 앱 시작 후 실제 호출 가능한 경로에 연결됨 |
| 구현됨, 미연결 | 코드가 있으나 시스템 등록 또는 호출 경로가 없음 |
| 골격/예정 | 타입·파일·주석만 있거나 핵심 로직이 비어 있음 |
| 현재 | 2026-07-31 소스 스냅샷의 관찰 |
| 제안 | 앞으로 적용할 수 있으나 현재 코드에는 없는 설계 |
| 검증 필요 | 코드만으로 실행 시점/결과를 확정하기 어려워 테스트가 필요한 부분 |

## 6. 원작 포팅 관련 용어

| 용어 | 의미 |
|---|---|
| Pascal Map | `assets/maps/*.pas`에 보존된 원작 맵 데이터/규칙 |
| WideString Map | Rust 소스에 유니코드 문자 배열로 옮긴 타일맵 |
| personalId | 맵 NPC 배열의 인덱스를 대화 식별자로 사용하는 원작 개념 |
| FACE_TABLE | 캐릭터 타입에서 BMP 시트의 기본 face 위치로 매핑하는 표 |
| ANIME_TABLE | 시간에 따라 A~D 프레임 패턴을 고르는 원작 애니메이션 표 |
| g_colorMask | 원작 화면 색조. 현재 `ScreenColorMask`로 포팅됨 |
| BLOCK_W/H_SIZE | 원작 타일 크기. 현재 28×32 픽셀 |

## 7. 이름이 비슷하지만 다른 것

| A | B | 차이 |
|---|---|---|
| `NpcTilePosition` | `TilePosition` | 전자는 NPC 의미 보존용, 후자는 여러 시스템이 공유하는 좌표 |
| `Direction` | `InputDirection` | 실제 이동 결과의 4방향 vs 최근 입력 의도의 Vec2 |
| `ConsoleLog` | `ActionLog` | 우측 대화/이벤트 vs 좌측 독백/도움말 |
| `MapEvent.flag` | `EventFlags` | 이벤트 정의에 붙은 플래그 ID vs 런타임 ID→bool 상태 |
| `MapTransition` | `map_transition_system` | 요청 데이터 Resource vs 요청 처리 함수 |
| `MapScript::on_talk` | `talk_data::get_talk_response` | 현재 주 실행 경로 vs 별도 함수형 대화 구현 |
| `GameState` | 현재 게임 상태 | enum은 존재하지만 Bevy State로 앱에 등록되지 않음 |
| `TileSheet` | `ObjectSheet` | 현재 타일/캐릭터 주 이미지 vs 미연결 별도 오브젝트 이미지 |
| `ProcessMap` | NPC LOS | 전자는 맵 타일용 15×15 연결 영역, 후자는 NPC별 Bresenham 3-ray 차폐 판정 |
| `is_transmittable_tile` | `casts_shadow` | 전자는 시야가 통과하는 타일, 후자는 그 정확한 반대인 그림자 생성 타일 |
