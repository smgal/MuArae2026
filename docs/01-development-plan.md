# AVEJ 게임 포팅 개발 계획서 (Rust + Bevy + Cursor)

## 프로젝트 개요

### 목표
2005년에 Delphi/Pascal로 제작된 AVEJ 게임을 Rust + Bevy Engine으로 포팅

### 선택된 기술 스택
- **언어**: Rust
- **게임 엔진**: Bevy 0.18+
- **개발 도구**: Cursor (AI 보조)
- **렌더링**: wgpu (Vulkan/Metal/DX12/WebGPU)

### 개발자 배경
- C++ 20년 경력
- Rust 학습 시간: 3-5일 (예상)
- Cursor AI 활용

### 참조 문서
- **원본 분석**: `../reference/` 디렉토리의 모든 문서
- **원본 소스**: `../reference/REF_win32-game-avej-prototype/`
- **최종 결정**: `../reference/DECISION.md`

## 개발 일정 개요

**총 개발 기간**: 약 14-18주 (3.5-4개월)
- **학습 시간**: 3-5일 (C++ 경력 + Cursor)
- **실제 개발**: 14-18주

## Phase 1: 프로젝트 설정 및 기본 구조 (Week 1-2)

### 목표
- Rust + Bevy 개발 환경 구축
- 기본 프로젝트 구조 생성
- 원본 프로젝트 구조 이해

### 체크리스트

#### 1.1 개발 환경 설정
- [x] Rust 설치 확인 (`rustc --version`, `cargo --version`)
- [x] Bevy 프로젝트 생성 (`cargo new avej-game --bin`)
- [x] `Cargo.toml`에 Bevy 의존성 추가
- [x] Cursor에서 프로젝트 열기
- [x] 기본 빌드 및 실행 테스트 (`cargo run`)

**참조**: 
- Bevy 공식 문서: https://bevyengine.org/learn/book/getting-started/setup/
- Rust 설치: https://www.rust-lang.org/tools/install

**검증 기준**: 
- ✅ `cargo run`으로 빈 창이 열림
- ✅ Bevy 기본 예제가 실행됨

#### 1.2 프로젝트 구조 생성
- [x] `src/` 디렉토리 구조 생성
  - [x] `src/main.rs` - 진입점
  - [x] `src/core/` - 핵심 시스템
  - [x] `src/systems/` - 게임 시스템
  - [x] `src/components/` - ECS 컴포넌트
  - [x] `src/resources/` - 리소스
  - [x] `src/utils/` - 유틸리티
- [x] `assets/` 디렉토리 생성
  - [x] `assets/sprites/` - 스프라이트 이미지
  - [x] `assets/maps/` - 맵 데이터 (JSON)
  - [x] `assets/fonts/` - 폰트 파일
- [x] `Cargo.toml` 설정 확인

**프로젝트 구조 예시**:
```
avej-game/
├── Cargo.toml
├── Cargo.lock
├── assets/
│   ├── sprites/
│   ├── maps/
│   └── fonts/
└── src/
    ├── main.rs
    ├── core/
    ├── systems/
    ├── components/
    ├── resources/
    └── utils/
```

**검증 기준**: 
- ✅ 프로젝트 구조가 생성됨
- ✅ `cargo build` 성공

#### 1.3 원본 프로젝트 분석 (참조)
- [x] `../reference/01-overview.md` 읽기
- [x] `../reference/02-architecture.md` 읽기
- [x] 원본 소스 코드 구조 파악
  - [x] `../reference/REF_win32-game-avej-prototype/` 디렉토리 탐색
  - [x] 주요 파일 목록 확인
  - [x] 데이터 구조 파악

**참조 문서**:
- `../reference/01-overview.md` - 프로젝트 개요
- `../reference/02-architecture.md` - 아키텍처 분석
- `../reference/10-data-structures.md` - 데이터 구조

**검증 기준**: 
- ✅ 원본 프로젝트 구조 이해
- ✅ 주요 시스템 파악

## Phase 2: 타일맵 시스템 구현 (Week 3-4)

### 목표
- 타일맵 렌더링 시스템 구현
- 맵 데이터 로딩
- 기본 맵 1개 표시

### 체크리스트

#### 2.1 타일 이미지 준비
- [x] 원본 타일 이미지 추출 (임베딩된 리소스 확인 완료)
  - [x] `../reference/REF_win32-game-avej-prototype/`에서 타일 이미지 찾기
  - [ ] 타일 이미지를 `assets/sprites/tiles/`에 복사 (향후 작업)
- [ ] 타일 이미지 포맷 변환 (필요시)
  - [ ] BMP → PNG 변환 (필요시)
  - [x] 타일 크기 확인 (28x32 픽셀) - constants.rs에 정의됨
- [ ] 타일셋 이미지 생성
  - [ ] 타일들을 하나의 이미지로 합치기 (선택사항)
  - [ ] 또는 개별 타일 이미지 사용

**참조**: 
- `../reference/03-rendering-system.md` - 렌더링 시스템 분석
- `../reference/10-data-structures.md` - 타일 타입 정의

**검증 기준**: 
- ✅ 타일 이미지가 `assets/sprites/tiles/`에 있음
- ✅ 이미지가 정상적으로 로드됨

#### 2.2 맵 데이터 구조 정의
- [x] `src/resources/map_data.rs` 생성
- [x] 맵 데이터 구조 정의
  ```rust
  pub struct MapData {
      pub map_id: u32,
      pub width: u32,
      pub height: u32,
      pub tiles: Vec<Vec<TileId>>,
      pub events: Vec<MapEvent>,
      pub npcs: Vec<NPCSpawn>,
  }
  ```
- [x] 타일 ID 타입 정의
  ```rust
  pub type TileId = u32;
  ```
- [x] 이벤트 구조 정의
- [x] NPC 스폰 구조 정의

**참조**: 
- `../reference/08-map-system.md` - 맵 시스템 분석
- `../reference/10-data-structures.md` - 데이터 구조

**검증 기준**: 
- ✅ 맵 데이터 구조가 정의됨
- ✅ 컴파일 성공

#### 2.3 맵 데이터 변환 스크립트
- [x] 원본 맵 데이터 파싱 스크립트 작성
  - [x] `scripts/convert_map.py` Python 스크립트 생성
  - [x] 원본 문자열 배열을 JSON으로 변환
- [x] 맵 1개 변환 테스트
  - [x] `UMapData01.pas`의 맵 데이터 변환
  - [x] JSON 파일 생성 (`assets/maps/map01.json`)
- [x] 변환된 데이터 검증 (타일 데이터 변환 완료, 이벤트/NPC 파싱 개선 필요)

**참조**: 
- `../reference/REF_win32-game-avej-prototype/UMapData01.pas`
- `../reference/08-map-system.md` - 맵 데이터 구조

**검증 기준**: 
- ✅ 맵 데이터가 JSON으로 변환됨
- ✅ JSON 파일이 `assets/maps/`에 생성됨

#### 2.4 맵 로더 구현
- [x] `src/systems/map_loader.rs` 생성
- [x] JSON 맵 데이터 로딩 함수 구현
  ```rust
  pub fn load_map(map_id: u32) -> Result<MapData, MapLoadError>
  ```
- [x] 에러 처리 구현
- [x] 맵 데이터 검증 로직

**검증 기준**: 
- ✅ 맵 데이터가 정상적으로 로드됨
- ✅ 에러 처리가 작동함

#### 2.5 타일맵 렌더링 시스템
- [x] `src/systems/map_renderer.rs` 생성
- [x] 타일맵 렌더링 시스템 구현
  ```rust
  fn setup_map_system(...)
  ```
- [x] 타일 스프라이트 생성 (임시: 색상 사각형)
- [x] 타일 배치 로직 구현
- [x] 카메라 설정

**참조**: 
- `../reference/03-rendering-system.md` - 렌더링 시스템
- Bevy TileMap 예제

**검증 기준**: 
- ✅ 맵이 화면에 표시됨
- ✅ 타일이 정확한 위치에 배치됨

## Phase 3: 플레이어 시스템 구현 (Week 5-6)

### 목표
- 플레이어 엔티티 생성
- 플레이어 이동 구현
- 충돌 감지

### 체크리스트

#### 3.1 플레이어 컴포넌트 정의
- [x] `src/components/player.rs` 생성
- [x] 플레이어 컴포넌트 정의
  ```rust
  #[derive(Component)]
  pub struct Player {
      pub name: String,
  }
  
  #[derive(Component)]
  pub struct TilePosition {
      pub x: u32,
      pub y: u32,
  }
  
  #[derive(Component)]
  pub enum Direction { ... }
  ```
- [x] 능력치 구조 정의 (`PlayerAbility`)
- [x] 파라미터 구조 정의 (`PlayerParameter`)
- [x] 방향 열거형 정의 (`Direction`)

**참조**: 
- `../reference/05-player-system.md` - 플레이어 시스템 분석
- `../reference/10-data-structures.md` - 데이터 구조

**검증 기준**: 
- ✅ 컴포넌트가 정의됨
- ✅ 컴파일 성공

#### 3.2 플레이어 스프라이트
- [x] 플레이어 스프라이트 이미지 준비 (임시: 색상 사각형 사용)
  - [ ] 원본에서 플레이어 스프라이트 추출 (향후 작업)
  - [ ] `assets/sprites/characters/`에 저장 (향후 작업)
- [x] 플레이어 엔티티 생성 시스템
  ```rust
  fn spawn_player_system(...)
  ```

**검증 기준**: 
- ✅ 플레이어 스프라이트가 화면에 표시됨

#### 3.3 플레이어 이동 시스템
- [x] `src/systems/player_movement.rs` 생성
- [x] 키보드 입력 처리
  ```rust
  fn player_input_system(
      keyboard_input: Res<ButtonInput<KeyCode>>,
      mut query: Query<(&mut Transform, &mut TilePosition, &mut Direction), With<Player>>,
  )
  ```
- [x] 이동 로직 구현
  - [x] 방향키 입력 처리 (방향키 + WASD)
  - [x] 이동 속도 적용
  - [x] 방향 전환
- [ ] 애니메이션 처리 (기본) - 향후 작업

**참조**: 
- `../reference/05-player-system.md` - 플레이어 이동 시스템
- `../reference/04-game-logic.md` - 게임 로직

**검증 기준**: 
- ✅ 방향키로 플레이어가 이동함
- ✅ 방향이 정확히 전환됨

#### 3.4 충돌 감지 시스템
- [x] `src/systems/collision.rs` 생성
- [x] 타일 충돌 체크 함수 구현
  ```rust
  fn check_tile_collision(tile_x: u32, tile_y: u32, map_data: &MapData) -> bool
  ```
- [x] 이동 가능 여부 체크
- [x] 벽 충돌 처리
- [x] 플레이어 이동 시스템에 통합 (`player_collision_system`)

**참조**: 
- `../reference/04-game-logic.md` - 충돌 감지
- `../reference/08-map-system.md` - 타일 속성

**검증 기준**: 
- ✅ 플레이어가 벽에 충돌함
- ✅ 이동 불가능한 타일에서 멈춤

#### 3.5 카메라 시스템
- [x] 카메라 설정
- [x] 플레이어 추적 시스템
  ```rust
  fn camera_follow_player_system(...)
  ```
- [ ] 스무스 추적 구현 (향후 개선)

**검증 기준**: 
- ✅ 카메라가 플레이어를 추적함
- ✅ 부드러운 이동

## Phase 4: 이벤트 시스템 구현 (Week 7-9)

### 목표
- 이벤트 시스템 구현
- On 이벤트 처리
- Open/Read/Search 이벤트 처리

### 체크리스트

#### 4.1 이벤트 컴포넌트 정의
- [x] `src/components/events.rs` 생성 (실제 구현: `src/resources/map_data.rs` 및 `event_state.rs`에 정의됨)
- [x] 이벤트 타입 정의
  ```rust
  #[derive(Component, Clone, Copy)]
  pub enum EventType {
      On,
      Open,
      Read,
      Search,
      Action,
      Time,
  }
  
  #[derive(Component)]
  pub struct MapEvent {
      pub event_type: EventType,
      pub event_id: u32,
      pub flag: u32,
      pub position: Vec2,
  }
  ```
- [x] 이벤트 리소스 정의

**참조**: 
- `../reference/04-game-logic.md` - 이벤트 시스템
- `../reference/10-data-structures.md` - 이벤트 구조

**검증 기준**: 
- ✅ 이벤트 컴포넌트가 정의됨
- ✅ 컴파일 성공

#### 4.2 이벤트 등록 시스템
- [x] `src/systems/event_manager.rs` 생성
- [x] 맵 로딩 시 이벤트 등록
  ```rust
  fn register_map_events_system(
      mut commands: Commands,
      map_data: Res<MapData>,
  )
  ```
- [x] 이벤트 엔티티 생성
- [x] 이벤트 위치 설정

**검증 기준**: 
- ✅ 맵 로딩 시 이벤트가 등록됨
- ✅ 이벤트가 정확한 위치에 있음

#### 4.3 On 이벤트 처리
- [x] 타일 진입 감지 시스템
  ```rust
  fn check_on_event_system(
      player_query: Query<&Transform, With<Player>>,
      event_query: Query<(&Transform, &MapEvent), (With<MapEvent>, With<EventType::On>)>,
  )
  ```
- [x] 이전 타일 위치 추적
- [x] 타일 변경 감지
- [x] 이벤트 트리거 로직
- [x] 이벤트 플래그 체크

**참조**: 
- `../reference/04-game-logic.md` - On 이벤트 처리

**검증 기준**: 
- ✅ 플레이어가 타일에 진입 시 이벤트 발생
- ✅ 이벤트 플래그가 정상 작동함

#### 4.4 Open 이벤트 처리
- [x] Open 이벤트 감지 시스템
- [x] 문 열기/닫기 로직
- [x] 타일 상태 변경
- [x] 이벤트 플래그 업데이트

**참조**: 
- `../reference/04-game-logic.md` - Open 이벤트

**검증 기준**: 
- ✅ 문이 열리고 닫힘
- ✅ 타일 상태가 변경됨

#### 4.5 Read/Search 이벤트 처리
- [x] Read 이벤트 처리 시스템
- [x] Search 이벤트 처리 시스템
- [x] 이벤트 플래그 관리
- [x] 이벤트 제거 로직 (Search)

**참조**: 
- `../reference/04-game-logic.md` - Read/Search 이벤트

**검증 기준**: 
- ✅ Read 이벤트가 작동함
- ✅ Search 이벤트가 작동함

#### 4.6 시간 이벤트 처리
- [x] 시간 이벤트 리소스 정의
- [x] 시간 이벤트 등록 시스템
- [x] 시간 이벤트 체크 시스템
  ```rust
  fn check_time_event_system(
      time: Res<Time>,
      mut time_events: ResMut<TimeEvents>,
  )
  ```

**참조**: 
- `../reference/04-game-logic.md` - 시간 이벤트

**검증 기준**: 
- ✅ 시간 이벤트가 정확한 시간에 발생함

## Phase 5: UI 레이아웃 시스템 구현 (Week 18)

### 목표
- 4분할 화면 레이아웃 구현
- 카메라 뷰포트 설정
- 각 영역별 UI 패널 생성

### 레이아웃 사양
- **분할 비율**:
    - 가로: 좌 50% / 우 50% (1:1)
    - 세로: 상 80% / 하 20% (4:1)
- **영역 구성**:
    1. **좌상단 (Map View)**: 게임 메인 화면 (클리핑 적용)
    2. **우상단 (Event Log)**: 스크롤 가능한 이벤트 로그/대화 콘솔
    3. **좌하단 (Status)**: 고정된 플레이어 상태창
    4. **우하단 (Input)**: 액션 입력 버튼 영역

### 구현 전략
1. **카메라 뷰포트**: 메인 게임 카메라를 좌상단 영역으로 제한
2. **Bevy UI**: 우상단, 좌하단, 우하단 패널은 Bevy UI (Flexbox) 사용
    - **우상단**: `Overflow::Hidden` 및 스크롤 기능 구현
    - **하단 패널**: 고정된 HUD 레이아웃
3. **클리핑**: 모든 영역이 콘텐츠를 벗어나지 않도록 클리핑 처리

### 작업 파일
- `src/ui/layout.rs` (신규): 메인 UI 레이아웃 설정
- `src/ui/console.rs` (신규): 이벤트 로그 시스템
- `src/ui/status.rs` (신규): 상태창 패널
- `src/ui/input.rs` (신규): 입력 패널
- `src/systems/camera.rs`: 뷰포트 리사이징 지원 추가

## Phase 6: 향후 과제 (진행 예정)

### 목표
- 대화 UI 구현
- 한글 입력 처리
- NPC 대화 시스템

### 체크리스트

#### 5.1 대화 UI 컴포넌트
- [ ] `src/ui/dialogue.rs` 생성
- [ ] 대화 박스 UI 생성
  ```rust
  fn spawn_dialogue_ui(mut commands: Commands, asset_server: Res<AssetServer>)
  ```
- [ ] 텍스트 표시 영역
- [ ] 입력 영역
- [ ] UI 스타일 설정

**참조**: 
- `../reference/07-dialogue-system.md` - 대화 시스템
- `../reference/03-rendering-system.md` - 텍스트 렌더링

**검증 기준**: 
- ✅ 대화 UI가 화면에 표시됨
- ✅ 텍스트가 정상 표시됨

#### 5.2 한글 폰트 설정
- [ ] 한글 폰트 파일 준비
  - [ ] `assets/fonts/`에 한글 폰트 추가
  - [ ] Noto Sans KR 또는 다른 한글 폰트
- [ ] 폰트 로딩
- [ ] 텍스트 렌더링 테스트

**참조**: 
- `../reference/03-rendering-system.md` - 한글 렌더링
- `../reference/07-dialogue-system.md` - 한글 입력

**검증 기준**: 
- ✅ 한글이 정상적으로 표시됨

#### 5.3 입력 처리 시스템
- [ ] `src/systems/input_handler.rs` 생성
- [ ] 키보드 입력 처리
  ```rust
  fn handle_keyboard_input_system(
      mut char_evr: EventReader<ReceivedCharacter>,
      mut dialogue_state: ResMut<DialogueState>,
  )
  ```
- [ ] 한글 입력 처리 (Bevy가 자동 처리)
- [ ] 입력 문자열 관리
- [ ] 커서 표시

**참조**: 
- `../reference/07-dialogue-system.md` - 입력 처리
- Bevy UI 입력 예제

**검증 기준**: 
- ✅ 키보드 입력이 정상 작동함
- ✅ 한글 입력이 정상 작동함

#### 5.4 대화 시스템
- [ ] `src/systems/dialogue.rs` 생성
- [ ] 대화 상태 관리
  ```rust
  #[derive(Resource)]
  pub struct DialogueState {
      pub is_active: bool,
      pub current_npc: Option<Entity>,
      pub input_text: String,
  }
  ```
- [ ] 대화 시작/종료 로직
- [ ] 키워드 처리 시스템
- [ ] 대화 데이터 로딩

**참조**: 
- `../reference/07-dialogue-system.md` - 대화 시스템
- `../reference/REF_win32-game-avej-prototype/UMapData01.pas` - 대화 데이터

**검증 기준**: 
- ✅ 대화가 시작되고 종료됨
- ✅ 키워드가 정상 처리됨

#### 5.5 NPC 시스템
- [ ] `src/components/npc.rs` 생성
- [ ] NPC 컴포넌트 정의
- [ ] NPC 스폰 시스템
- [ ] NPC 대화 데이터 연결

**참조**: 
- `../reference/05-player-system.md` - NPC 시스템
- `../reference/08-map-system.md` - NPC 데이터

**검증 기준**: 
- ✅ NPC가 맵에 표시됨
- ✅ NPC와 대화 가능

## Phase 6: 인벤토리 시스템 구현 (Week 12-13)

### 목표
- 인벤토리 시스템 구현
- 아이템 관리
- 아이템 사용

### 체크리스트

#### 6.1 아이템 컴포넌트 정의
- [x] `src/components/items.rs` 생성
- [x] 아이템 타입 정의
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct Item {
      pub item_id: u32,
      pub aux1: u32,
      pub aux2: u32,
  }
  
  #[derive(Component, Debug, Default)]
  pub struct Inventory {
      pub items: Vec<Item>,
  }
  ```
- [x] 아이템 타입 열거형 (필요 시 ID 상수로 처리)
- [x] 아이템 데이터베이스 (향후 리소스로 구현)

**참조**: 
- `../reference/06-inventory-system.md` - 인벤토리 시스템
- `../reference/10-data-structures.md` - 아이템 구조

**검증 기준**: 
- ✅ 아이템 컴포넌트가 정의됨
- ✅ 컴파일 성공

#### 6.2 인벤토리 관리 시스템
- [x] `src/systems/inventory.rs` 생성
- [x] 아이템 추가 함수 (InventoryAction::AddItem 이벤트로 처리)
  ```rust
  fn inventory_system(
      mut events: EventReader<InventoryAction>,
      mut query: Query<&mut Inventory, With<Player>>,
  )
  ```
- [x] 아이템 제거 함수 (InventoryAction::RemoveItem 이벤트로 처리)
- [x] 아이템 검색 함수 (Inventory::has_item 구현)
- [x] 인벤토리 정리 함수 (InventoryAction::Clear 구현)

**검증 기준**: 
- ✅ 아이템이 추가됨
- ✅ 아이템이 제거됨
- ✅ 아이템 검색이 작동함

#### 6.3 인벤토리 UI
- [x] `src/ui/inventory.rs` 생성
- [x] 인벤토리 UI 생성 (I 키로 토글)
- [x] 아이템 목록 표시 (ItemRegistry 연동)
- [x] 아이템 이름 표시 (설명 포함)
- [ ] 아이템 선택 기능 (향후 마우스/키보드 네비게이션 추가)

**참조**: 
- `../reference/06-inventory-system.md` - 인벤토리 UI

**검증 기준**: 
- ✅ 인벤토리 UI가 표시됨
- ✅ 아이템 목록이 정상 표시됨

#### 6.4 아이템 사용 시스템
- [x] 아이템 사용 처리 시스템 (InventoryAction::UseItem)
- [x] 아이템별 사용 로직 (inventory.rs match 구문)
  - [x] 열쇠 사용 (확인 메시지)
  - [ ] 책 읽기 (대화 시스템 연동 필요)
  - [ ] 메모 읽기 (대화 시스템 연동 필요)
- [x] 이벤트 연동 (기반 마련됨)

**참조**: 
- `../reference/06-inventory-system.md` - 아이템 사용
- `../reference/09-resource-management.md` - 책/메모 시스템

**검증 기준**: 
- ✅ 아이템이 정상 사용됨
- ✅ 아이템별 특수 동작이 작동함

## Phase 7: 맵 전환 시스템 구현 (Week 14)

### 목표
- 맵 전환 시스템 구현
- 계단 처리
- 플레이어 위치 저장/복원

### 체크리스트

#### 7.1 맵 전환 리소스
- [ ] 맵 전환 상태 리소스 정의
  ```rust
  #[derive(Resource)]
  pub struct MapTransition {
      pub current_map_id: u32,
      pub pending_map_id: Option<u32>,
      pub player_position: Option<Vec2>,
  }
  ```
- [ ] 맵 전환 이벤트 정의

**참조**: 
- `../reference/04-game-logic.md` - 맵 전환
- `../reference/08-map-system.md` - 맵 전환

**검증 기준**: 
- [x] 7.1. 맵 전환 매니저 리소스 구현 (타겟 맵 ID, 플레이어 위치 저장)
- [x] 7.2. 계단/이동 타일 감지 시스템 개발
- [x] 7.3. 맵 데이터 언로드 및 새 맵 로드 처리
- [x] 7.4. 플레이어 위치 재조정 로직
- [ ] 7.5. 맵 전환 페이드 효과 (선택)

#### 7.2 계단 감지 시스템
- [x] 계단 타일 감지
- [x] 계단 타입 판별 (위/아래)
- [x] 맵 전환 트리거
- [x] 위치 오프셋 계산

**참조**: 
- `../reference/04-game-logic.md` - 계단 처리
- `../reference/08-map-system.md` - 계단 타일

**검증 기준**: 
- ✅ 계단을 밟으면 맵 전환됨
- ✅ 플레이어 위치가 정확히 설정됨

#### 7.3 맵 전환 시스템
- [ ] `src/systems/map_transition.rs` 생성
- [ ] 맵 언로드 시스템
- [ ] 새 맵 로드 시스템
- [ ] 플레이어 위치 복원
- [ ] 이벤트 재등록

**검증 기준**: 
- ✅ 맵 전환이 정상 작동함
- ✅ 플레이어 위치가 정확함
- ✅ 이벤트가 정상 등록됨

## Phase 8: 저장/로드 시스템 구현 (Week 15)

### 목표
- 게임 상태 저장 시스템
- 게임 상태 로드 시스템
- 저장 파일 검증
- **스키마 변경 대응**: 필드 추가 시 자동 기본값 반영 (하위 호환성)
- **버전 관리**: 저장 파일 버전과 코드 버전 간 호환성 체크

### 체크리스트

#### 8.1 저장 데이터 구조 정의
- [ ] `src/resources/save_data.rs` 생성
- [ ] 저장 데이터 구조 정의
  ```rust
  #[derive(Serialize, Deserialize)]
  #[serde(default)] // 필드 추가 시 호환성 보장
  pub struct SaveData {
      pub version: u32,
      pub event_flags: EventFlags,
      pub map_data: MapSaveData,
      pub player_data: PlayerSaveData,
      pub inventory_data: InventorySaveData,
  }
  ```
- [ ] Serialize/Deserialize 트레이트 구현

**참조**: 
- `../reference/10-data-structures.md` - 저장 포맷
- `serde` 크레이트 사용

**검증 기준**: 
- ✅ 저장 데이터 구조가 정의됨
- ✅ 직렬화/역직렬화 작동

#### 8.2 저장 시스템
- [ ] `src/systems/save_system.rs` 생성
- [ ] 게임 상태 수집 함수
- [ ] JSON 직렬화
- [ ] 파일 저장 함수
  ```rust
  fn save_game_system(
      save_data: Res<SaveData>,
  ) -> Result<(), SaveError>
  ```
- [ ] 에러 처리

**검증 기준**: 
- ✅ 게임 상태가 파일에 저장됨
- ✅ 저장 파일이 정상 생성됨

#### 8.3 로드 시스템
- [ ] 파일 로드 함수
- [ ] JSON 역직렬화
- [ ] 게임 상태 복원
  ```rust
  fn load_game_system(
      mut commands: Commands,
  ) -> Result<SaveData, LoadError>
  ```
- [ ] 데이터 검증

**검증 기준**: 
- ✅ 저장 파일이 정상 로드됨
- ✅ 게임 상태가 정확히 복원됨

#### 8.4 저장/로드 UI
- [ ] 저장/로드 메뉴 UI
- [ ] 저장 슬롯 선택
- [ ] 저장 확인 다이얼로그
- [ ] 로드 확인 다이얼로그

**검증 기준**: 
- ✅ 저장/로드 UI가 작동함
- ✅ 저장 슬롯이 정상 작동함

## Phase 9: 렌더링 개선 (시야 및 그림자 처리) (Week 16)

### 목표
- 플레이어 시야 제한 (Fog of War)
- 벽에 의한 시야 가림 처리 (Shadow Casting)
- 렌더링 레이어 분리 (바닥 -> 그림자 -> 벽/오브젝트 -> 플레이어 -> 상단 벽)

### 체크리스트

#### 9.1 시야 시스템 (Fog of War)
- [ ] `src/systems/visibility.rs` 생성
- [ ] 플레이어 중심 시야 거리 계산
- [ ] 시야 밖 타일 어둡게 처리 (Masking)

#### 9.2 그림자 시스템 (Shadow Casting)
- [ ] 벽 타일 위치 파악
- [ ] 플레이어 위치 기준 그림자 영역 계산
- [ ] 그림자 폴리곤 또는 마스크 렌더링
  - 참고: 원본 `MakeShadow()` 함수 로직

#### 9.3 렌더링 레이어 개선
- [ ] 맵 렌더링 순서 재조정
  1. 바닥 타일
  2. 그림자 영역 (투명도 적용)
  3. 벽 하단 및 오브젝트
  4. 플레이어 및 NPC (Y-sorting)
  5. 벽 상단 (플레이어 가림 처리)

**참조**: 
- `../reference/03-rendering-system.md` - 그림자 시스템

**검증 기준**: 
- ✅ 시야 밖이 어둡게 표시됨
- ✅ 벽 뒤쪽이 자연스럽게 가려짐 (그림자)
- ✅ 플레이어가 벽 뒤로 갈 때 가려짐 처리

## Phase 10: 포커스 시스템 구현 (Week 17)

### 목표
- Look/Search/Talk 포커스 시스템 구현
- 오브젝트 탐색
- NPC 탐색

### 체크리스트

#### 9.1 포커스 컴포넌트 정의
- [ ] `src/components/focus.rs` 생성
- [ ] 포커스 타입 정의
  ```rust
  #[derive(Component)]
  pub enum FocusType {
      Disable,
      Look,
      Search,
      Talk,
      Enemy,
  }
  
  #[derive(Resource)]
  pub struct FocusState {
      pub focus_type: FocusType,
      pub selected_index: usize,
      pub locked_position: Option<Vec2>,
  }
  ```
**참조**: 
- `../reference/07-dialogue-system.md` - 포커스 시스템

**검증 기준**: 
- ✅ 포커스 컴포넌트가 정의됨

#### 9.2 Look 포커스 시스템
- [ ] `src/systems/focus_look.rs` 생성
- [ ] 방향 기반 탐색 벡터
- [ ] 오브젝트 탐색 로직
- [ ] 시야 체크
- [ ] 오브젝트 이름 표시

**참조**: 
- `../reference/07-dialogue-system.md` - Look 포커스

**검증 기준**: 
- ✅ Q 키로 Look 포커스 작동
- ✅ 오브젝트가 정상 탐색됨

#### 9.3 Search 포커스 시스템
- [ ] `src/systems/focus_search.rs` 생성
- [ ] 검색 가능한 오브젝트 탐색
- [ ] 검색 이벤트 확인
- [ ] 검색 결과 표시

**참조**: 
- `../reference/07-dialogue-system.md` - Search 포커스

**검증 기준**: 
- ✅ S 키로 Search 포커스 작동
- ✅ 검색 가능한 오브젝트 탐색됨

#### 9.4 Talk 포커스 시스템
- [ ] `src/systems/focus_talk.rs` 생성
- [ ] NPC 탐색 로직
- [ ] 거리 기반 정렬
- [ ] NPC 선택
- [ ] 대화 시작

**참조**: 
- `../reference/07-dialogue-system.md` - Talk 포커스

**검증 기준**: 
- ✅ W 키로 Talk 포커스 작동
- ✅ NPC가 정상 탐색됨
- ✅ 대화가 시작됨

## Phase 10: 모든 맵 포팅 (Week 17-18)

### 목표
- 모든 맵 데이터 변환
- 모든 맵 이벤트 포팅
- 모든 맵 테스트

### 체크리스트

#### 10.1 맵 데이터 변환
- [ ] 모든 맵 데이터 변환 스크립트 실행
  - [ ] UMapData01.pas → map01.json
  - [ ] UMapData02.pas → map02.json
  - [ ] UMapData03.pas → map03.json
  - [ ] UMapData04.pas → map04.json
  - [ ] UMapData05.pas → map05.json
  - [ ] UMapData06.pas → map06.json
  - [ ] UMapData_COSBEL01.pas → map07.json
- [ ] 변환된 데이터 검증
- [ ] JSON 파일이 `assets/maps/`에 생성됨

**참조**: 
- `../reference/REF_win32-game-avej-prototype/UMapData*.pas`
- `../reference/08-map-system.md` - 맵 데이터 구조

**검증 기준**: 
- ✅ 모든 맵이 JSON으로 변환됨
- ✅ 변환된 데이터가 정확함

#### 10.2 맵별 이벤트 포팅
- [ ] 각 맵의 이벤트 로직 포팅
  - [ ] InitProc 함수 포팅
  - [ ] TalkData 함수 포팅
  - [ ] EventData 함수 포팅
- [ ] 이벤트 함수를 Rust로 변환
- [ ] 이벤트 시스템에 통합

**참조**: 
- `../reference/REF_win32-game-avej-prototype/UMapData*.pas`
- `../reference/04-game-logic.md` - 이벤트 처리

**검증 기준**: 
- ✅ 모든 맵의 이벤트가 포팅됨
- ✅ 이벤트가 정상 작동함

#### 10.3 맵 테스트
- [ ] 각 맵별 테스트 체크리스트 작성
- [ ] 맵 로딩 테스트
- [ ] 이벤트 테스트
- [ ] 맵 전환 테스트
- [ ] 버그 수정

**검증 기준**: 
- ✅ 모든 맵이 정상 작동함
- ✅ 모든 이벤트가 정상 작동함

## Phase 11: 완성도 향상 및 최적화 (Week 19-20)

### 목표
- 성능 최적화
- UI 개선
- 버그 수정
- 최종 테스트

### 체크리스트

#### 11.1 성능 최적화
- [ ] 프로파일링 수행
  - [ ] `cargo flamegraph` 사용
  - [ ] 병목 구간 식별
- [ ] 렌더링 최적화
  - [ ] 배치 렌더링 적용
  - [ ] 프러스텀 컬링 구현
- [ ] 메모리 최적화
  - [ ] 객체 풀링 적용
  - [ ] 메모리 누수 수정
- [ ] 로딩 최적화
  - [ ] 비동기 로딩 구현
  - [ ] 로딩 화면 추가

**검증 기준**: 
- ✅ 60 FPS 유지
- ✅ 메모리 사용량 합리적
- ✅ 로딩 시간 3초 이내

#### 11.2 UI 개선
- [ ] UI 스타일 개선
- [ ] 애니메이션 추가
- [ ] 색상 및 레이아웃 조정
- [ ] 사용성 개선

**검증 기준**: 
- ✅ UI가 완성됨
- ✅ 사용성이 양호함

#### 11.3 버그 수정
- [ ] 버그 리스트 작성
- [ ] 우선순위 설정
- [ ] 크리티컬 버그 수정
- [ ] 주요 버그 수정
- [ ] 사소한 버그 수정

**검증 기준**: 
- ✅ 버그가 최소화됨

#### 11.4 최종 테스트
- [ ] 전체 게임플레이 테스트
- [ ] 모든 기능 테스트
- [ ] 크로스 플랫폼 테스트 (선택)
- [ ] 성능 테스트
- [ ] 사용자 테스트 (선택)

**검증 기준**: 
- ✅ 모든 기능이 정상 작동함
- ✅ 성능이 양호함
- ✅ 게임이 완성됨

## 개발 가이드라인

### 코드 스타일
- Rust 표준 코딩 스타일 준수
- `rustfmt` 사용
- `clippy` 사용

### 커밋 메시지
- 명확한 커밋 메시지 작성
- Phase와 작업 항목 명시
- 예: `[Phase 2] 타일맵 렌더링 시스템 구현`

### 테스트
- 각 Phase 완료 시 테스트 수행
- 기능별 단위 테스트 (선택)
- 통합 테스트

### 문서화
- 코드 주석 작성
- API 문서 작성 (`cargo doc`)
- 개발 진행 상황 문서화

## 문제 해결 가이드

### 컴파일 에러
1. 에러 메시지 확인
2. Cursor AI에게 에러 설명 요청
3. 참조 문서 확인 (`../reference/`)
4. Bevy 문서 확인

### 런타임 에러
1. 로그 확인
2. 디버거 사용
3. Cursor AI에게 도움 요청

### 성능 이슈
1. 프로파일링 수행
2. 병목 구간 식별
3. 최적화 기법 적용

## 참조 자료

### 원본 분석 문서
- `../reference/01-overview.md` - 프로젝트 개요
- `../reference/02-architecture.md` - 아키텍처 분석
- `../reference/03-rendering-system.md` - 렌더링 시스템
- `../reference/04-game-logic.md` - 게임 로직
- `../reference/05-player-system.md` - 플레이어 시스템
- `../reference/06-inventory-system.md` - 인벤토리 시스템
- `../reference/07-dialogue-system.md` - 대화 시스템
- `../reference/08-map-system.md` - 맵 시스템
- `../reference/09-resource-management.md` - 리소스 관리
- `../reference/10-data-structures.md` - 데이터 구조
- `../reference/11-dependencies.md` - 의존성 분석

### 원본 소스 코드
- `../reference/REF_win32-game-avej-prototype/` - 원본 Delphi/Pascal 소스

### 외부 자료
- Bevy 공식 문서: https://bevyengine.org/learn/book/
- Rust 공식 문서: https://doc.rust-lang.org/
- Bevy 예제: https://github.com/bevyengine/bevy/tree/main/examples

## 다음 단계

이 계획서를 기반으로 Phase 1부터 순차적으로 개발을 진행합니다.

각 Phase 완료 시 체크리스트를 확인하고, 다음 Phase로 진행합니다.
