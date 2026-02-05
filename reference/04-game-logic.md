# 게임 로직 시스템 분석

## 개요

AVEJ 게임의 게임 로직은 UGameMain.pas와 UTileMap.pas를 중심으로 구성되어 있으며, 이벤트 기반 시스템과 상태 머신을 활용합니다.

## 게임 루프

### 메인 게임 루프 구조

```pascal
procedure TGameMain.Run()
begin
  case self.GameMode of
    gmGame:
      begin
        m_ProcAction();      // 게임 로직 업데이트
        if g_enableDisplay then
          m_ProcDisplay();   // 렌더링
      end;
    gmInventory:
      begin
        m_ProcAction();
        if g_enableDisplay then
          m_ProcDisplayInventory();
      end;
    gmReadBook, gmPressAnyKey:
      begin
        if g_enableDisplay then
          m_ProcDisplay();
      end;
  end;
  
  m_UpdateGameTick();  // 게임 틱 업데이트
end;
```

### 게임 모드

```pascal
TGameMode = (
  gmGame,        // 일반 게임 모드
  gmInventory,   // 인벤토리 모드 (미구현)
  gmReadBook,    // 책 읽기 모드
  gmPressAnyKey  // 키 입력 대기 모드
);
```

## 액션 처리 (m_ProcAction)

### 처리 순서

1. **플레이어 위치 계산**
   ```pascal
   g_baseXPos := g_tileMap.GetPC.m_pos.x;
   g_baseYPos := g_tileMap.GetPC.m_pos.y;
   m_xMap := g_baseXPos div BLOCK_W_SIZE;
   m_yMap := g_baseYPos div BLOCK_H_SIZE;
   ```

2. **맵 오프셋 계산**
   ```pascal
   m_xMapOffset := g_baseXPos - m_xMap * BLOCK_W_SIZE;
   m_yMapOffset := g_baseYPos - m_yMap * BLOCK_H_SIZE;
   ```

3. **플레이어 액션 처리**
   ```pascal
   for i := 0 to pred(MAX_PLAYER) do begin
     if assigned(g_tileMap.GetPlayer(i)) then
       g_tileMap.GetPlayer(i).DoAction(m_TickCount);
   end;
   ```

4. **플레이어 정렬**
   ```pascal
   g_tileMap.ArrangePlayer();
   ```

5. **렌더링용 정렬**
   - Y 좌표 기준 버블 정렬
   - 화면에 보이는 플레이어만 정렬

## 타일맵 시스템 (UTileMap.pas)

### 맵 데이터 구조

```pascal
TMapData = record
  tile: longword;   // 타일 ID
  event: TEvent;    // 이벤트 정보
end;

TTileMapHeader = record
  xMapSize: integer;      // 맵 너비
  yMapSize: integer;      // 맵 높이
  xMapPitch: integer;     // 맵 피치 (메모리 정렬)
  mapId: integer;         // 맵 ID
  maxEvent: integer;      // 최대 이벤트 수
  maxTimeEvent: integer;  // 최대 시간 이벤트 수
  timeEvent: array[0..pred(MAX_TIME_EVENT)] of TTimeEvent;
end;
```

### 맵 초기화

#### 문자열 배열에서 맵 생성

```pascal
procedure TTileMap.Init(pMapString: Pstring; nMapData: integer)
```

**프로세스**:
1. 맵 크기 계산 (최대 너비 찾기)
2. 메모리 할당
3. 문자를 타일 ID로 변환 (`fnChar2MapProc`)
4. 타일 데이터 저장

#### 문자 → 타일 변환

```pascal
function s_DefaultChar2Map(cTemp: char): longword
```

**매핑 예시**:
- `' '`: FLOOR_INNER_TILE1
- `'+'`: WALL_BASE
- `'*'`: OBJ_DOOR_CLOSE
- `'8'`: OBJ_DOOR_OPEN
- `'N'`: OBJ_DOOR_NAMED_CLOSE
- `'v'`: OBJ_TELEVISION
- `'b'`: OBJ_BED
- 등등...

### 타일 속성 검사

#### 이동 가능 여부

```pascal
function IsMoveable(x, y: integer; defaultOutOfRangeFlag: boolean = FALSE): boolean
```

**체크 조건**:
- `MOVEABLE_TILE_SET`에 포함된 타일인지 확인
- 바닥, 계단, 열린 문 등

#### 벽 여부

```pascal
function IsWall(x, y: integer): boolean
```

**체크 조건**:
- `WALL_BASE..WALL_END` 범위
- `OBJ_DOOR_BASE..OBJ_DOOR_END` 범위

#### 투과 가능 여부

```pascal
function Istransmitable(x, y: integer; defaultOutOfRangeFlag: boolean = FALSE): boolean
```

**체크 조건**:
- 시야/빛이 통과할 수 있는 타일인지 확인
- 그림자 계산에 사용

## 이벤트 시스템

### 이벤트 타입

```pascal
TEventType = (
  etOn,          // 타일에 올라갔을 때
  etOpen,        // 열기 액션
  etRead,        // 읽기 액션
  etReadQuery,   // 읽기 가능 여부 확인
  etSearch,      // 검색 액션
  etSearchQuery, // 검색 가능 여부 확인
  etAction,      // 일반 액션
  etTime         // 시간 이벤트
);
```

### 이벤트 구조

```pascal
TEvent = record
  case longword of
    0: (value: longword);
    1: (_id: word; _type: byte; _count: byte);
end;
```

**비트 구조**:
- `_count`: 이벤트 개수 (같은 위치의 중복 이벤트)
- `_type`: 이벤트 타입
- `_id`: 이벤트 리스트 인덱스

### 이벤트 리스트

```pascal
TMapEventList = record
  list: array[0..pred(MAX_EVENT_LIST_BLOCK)] of PMapEventData;
  pNext: PMapEventList;  // 연결 리스트
end;

TMapEventData = record
  mapPos: TPoint;
  eventType: TEventType;
  eventFlag: integer;
  id: integer;
end;
```

**특징**:
- 연결 리스트 구조로 확장 가능
- 각 블록에 최대 100개 이벤트
- 동적 할당

### 이벤트 등록

```pascal
procedure RegisterMapEvent(pos: TPoint; eventType: TEventType; 
                          eventId: integer; nEventFlag: integer)
```

**프로세스**:
1. 이벤트 플래그 확인 (`mapTag`)
2. 이벤트 리스트에 추가
3. 맵 데이터에 이벤트 정보 저장

### 이벤트 처리

#### On 이벤트 (타일 진입)

```pascal
function CheckOnEvent(x, y: integer; var dx, dy: integer): boolean
```

**처리**:
1. 타일 변경 감지
2. 새 타일의 On 이벤트 검색
3. 이벤트 프로시저 호출 (`fnEventProc`)
4. 계단 처리 (맵 전환)

#### Open 이벤트 (문 열기)

```pascal
function CheckOpenEvent(x, y: integer): boolean
```

**처리**:
1. Open 이벤트 검색
2. 이벤트 프로시저 호출
3. 성공 시 타일 상태 변경 (문 열림/닫힘)

#### Read 이벤트 (읽기)

```pascal
function QueryReadingEvent(x, y: integer): boolean
function CheckReadEvent(x, y: integer): boolean
```

**처리**:
- `QueryReadingEvent`: 읽기 가능 여부만 확인
- 실제 읽기는 게임 로직에서 처리

#### Search 이벤트 (검색)

```pascal
function CheckSearchEvent(x, y: integer): boolean
function QuerySearchEvent(x, y: integer): boolean
```

**처리**:
- `QuerySearchEvent`: 검색 가능 여부 확인
- `CheckSearchEvent`: 실제 검색 수행 및 이벤트 제거

#### Action 이벤트 (일반 액션)

```pascal
function CheckActionEvent(x, y: integer): boolean
```

**처리**:
- 특수 아이템 사용 시 호출
- TV 리모컨, 책, 포스터 등

#### Time 이벤트 (시간 기반)

```pascal
procedure RegisterTimeEvent(reachedTick: longword; eventId: integer)
function CheckTimeEvent(refTick: longword): boolean
```

**특징**:
- 게임 틱 기준으로 실행
- 정렬된 배열로 관리 (최소 힙)
- 최대 10개까지 등록 가능

## 맵 전환 시스템

### 맵 전환 프로세스

```mermaid
sequenceDiagram
    participant Player as UPlayer
    participant TileMap as UTileMap
    participant GameMain as UGameMain
    participant MapData as UMapData*
    
    Player->>TileMap: Move() (계단 타일)
    TileMap->>TileMap: CheckOnEvent()
    TileMap->>GameMain: SendCommand(LOAD_SCRIPT_STAIRS)
    GameMain->>GameMain: ProcGameCommand()
    GameMain->>TileMap: Free()
    GameMain->>MapData: 맵 데이터 가져오기
    GameMain->>TileMap: Create(newMapId)
    TileMap->>MapData: Init()
    TileMap->>MapData: fnInitProc()
    GameMain->>Player: 위치 조정
```

### 계단 처리

```pascal
// 계단 타일 감지
if tile in [STAIRS_DOWN_L, STAIRS_DOWN_R] then begin
  if MAP_DESC[m_.mapId].idDownStairs > 0 then begin
    g_gameMain.SendCommand(GAME_COMMAND_LOAD_SCRIPT_STAIRS, 
                          MAP_DESC[m_.mapId].idDownStairs);
    // 위치 오프셋 적용
    inc(g_tileMap.GetPC.m_pos.x, 
        MAP_DESC[newMapId].xOffUpStairs * BLOCK_W_SIZE);
    inc(g_tileMap.GetPC.m_pos.y, 
        MAP_DESC[newMapId].yOffUpStairs * BLOCK_H_SIZE);
  end;
end;
```

### 맵 설명 구조

```pascal
TMapDesc = record
  idString: string;              // 맵 ID 문자열
  nMapData: integer;             // 맵 데이터 크기
  pMapData: Pstring;             // 맵 데이터 포인터
  nMapDataW: integer;             // 와이드 문자열 맵 데이터 크기
  pMapDataW: Pwidestring;        // 와이드 문자열 맵 데이터 포인터
  nEventData: integer;           // 이벤트 데이터 개수
  pEventData: PMapEventDescarray; // 이벤트 데이터
  nNPCData: integer;             // NPC 데이터 개수
  pNPCData: PTMapNPCDescArray;   // NPC 데이터
  fnTalkProc: TFnTalkProc;       // 대화 처리 함수
  fnEventProc: TFnEventProc;     // 이벤트 처리 함수
  fnChar2MapProc: TFnChar2Map;   // 문자→타일 변환 함수
  fnInitProc: TFnInitProc;       // 초기화 함수
  idUpStairs: integer;           // 위로 가는 계단 맵 ID
  xOffUpStairs, yOffUpStairs: integer;  // 위 계단 오프셋
  idDownStairs: integer;         // 아래로 가는 계단 맵 ID
  xOffDownStairs, yOffDownStairs: integer; // 아래 계단 오프셋
end;
```

## 입력 처리 시스템

### 키 입력 처리

#### 키 다운 이벤트

```pascal
procedure TGameMain.ProcKeyDown(key: word)
```

**처리 분기**:
1. **대화 모드** (`m_focus.FocusType = ftTalk`):
   - 한글/영문 전환 (VK_HANGUL)
   - 입력 처리 (IME)
   - 대화 전송 (VK_RETURN)
   - 취소 (VK_ESCAPE)

2. **일반 모드**:
   - 액션 선택 (A-Z)
   - 포커스 해제 (VK_ESCAPE)

#### 키 업 이벤트

```pascal
procedure TGameMain.ProcKeyUp(key: word)
```

**처리**:
- 게임 모드별 처리
- 특수 키 조합 (Ctrl+N: 새 게임, Ctrl+L: 로드 등)

### 액션 선택

```pascal
procedure m_SelectAction(key: char)
```

**액션 매핑**:
- `'Q'`: Quick view (Look)
- `'W'`: Who (Talk)
- `'S'`: Search
- `'A'`: Action
- `'Z'`: Use item (Shift+Z: 이전 아이템)
- `'X'`: Inventory (미구현)

## 게임 틱 시스템

### 틱 업데이트

```pascal
procedure m_UpdateGameTick()
begin
  g_tileMap.CheckTimeEvent(g_refTick);  // 시간 이벤트 체크
  inc(g_refTick);
  if (g_refTick mod 20) = 0 then
    inc(g_refAnime);  // 애니메이션 틱 (1초에 3프레임)
end;
```

**틱 속도**:
- 게임 틱: 매 프레임 증가
- 애니메이션 틱: 20틱마다 증가 (약 3 FPS)

## 게임 명령 시스템

### 명령 타입

```pascal
const
  GAME_COMMAND_SHOW_MEMO          = GAME_COMMAND or 0;
  GAME_COMMAND_EXIT_GAME          = GAME_COMMAND or 1;
  GAME_COMMAND_LOAD_GAME          = GAME_COMMAND or 2;
  GAME_COMMAND_END_TALK           = GAME_COMMAND or 3;
  GAME_COMMAND_LOAD_SCRIPT        = GAME_COMMAND or 4;
  GAME_COMMAND_LOAD_SCRIPT_STAIRS  = GAME_COMMAND or 5;
  GAME_COMMAND_LOST_DEVICE        = GAME_COMMAND or 6;
```

### 명령 전송

```pascal
procedure SendCommand(command: word; param1: longint; param2: word)
```

**전송 방식**:
- Windows 메시지로 전송 (`WM_GAME_COMMAND`)
- 비동기 처리
- 맵 전환 시 `g_enableDisplay` 플래그로 렌더링 중지

### 명령 처리

```pascal
procedure ProcGameCommand(command: longint; param1: longint)
```

**처리 내용**:
- 메모 표시
- 대화 종료
- 맵 로딩
- 디바이스 복구
- 게임 로딩

## 상태 관리

### 이벤트 플래그 시스템

```pascal
s_eventFlag: record
  nameCognizing: array[1..MAX_MAP_DESC] of TSbyte;  // 이름 인식 플래그
  gameTag: array[1..MAX_MAP_DESC] of TSbyte;        // 게임 태그
  mapTag: array[1..MAX_MAP_DESC] of TSbyte;         // 맵 태그
end;
```

**용도**:
- `nameCognizing`: NPC 이름을 알고 있는지 여부
- `gameTag`: 게임 전체 상태 플래그
- `mapTag`: 맵별 이벤트 플래그

### 플래그 관리

```pascal
procedure SetMapFlag(mapId: integer; index: integer; flag: boolean = TRUE)
function GetMapFlag(mapId: integer; index: integer): boolean
```

**사용 예시**:
- 문 열림/닫힘 상태
- 아이템 획득 여부
- 이벤트 발생 여부

## 충돌 감지

### 플레이어 이동 테스트

```pascal
function TPlayer.m_MoveTest(x, y: integer): boolean
```

**체크 항목**:
1. 4개 모서리 타일의 이동 가능 여부
2. 다른 플레이어와의 충돌
3. 맵 경계 체크

### 충돌 해결

```pascal
function TPlayer.Move(dx, dy: integer; turnFace: boolean = TRUE): boolean
```

**처리**:
- 대각선 이동 시 X/Y 분리하여 체크
- 충돌 시 부분 이동 허용
- 타일 변경 시 On 이벤트 체크

## 시야 시스템

### 시야 체크

```pascal
function IsMyEyesReached(x1, y1: integer; x2, y2: integer): boolean
```

**알고리즘**:
- Bresenham 라인 알고리즘 사용
- 타일 단위로 체크
- 투과 불가능한 타일 발견 시 false 반환

### NPC 시야

```pascal
function TNonPlayer.m_IsSeen(x1, y1: integer; x2, y2: integer; 
                            var nReached: integer): boolean
```

**특징**:
- 3개 점으로 체크 (중심, 좌측, 우측)
- 시야에 따라 밝기 조절
- NPC 렌더링에 사용

## 포팅 시 고려사항

### 게임 루프

- **현재**: Windows 메시지 루프 기반
- **포팅**: 게임 엔진의 게임 루프 활용

### 이벤트 시스템

- **현재**: 함수 포인터 기반
- **포팅**: 
  - 이벤트 버스 시스템
  - 또는 게임 엔진의 이벤트 시스템

### 맵 데이터

- **현재**: 컴파일 타임 문자열 배열
- **포팅**: 
  - JSON/YAML 등 외부 파일
  - 또는 게임 엔진의 맵 에디터 포맷

### 상태 관리

- **현재**: 전역 변수 및 플래그 배열
- **포팅**: 
  - 상태 머신 패턴
  - 또는 게임 엔진의 상태 관리 시스템
