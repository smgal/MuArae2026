# 맵 시스템 분석

## 개요

맵 시스템은 게임의 공간을 정의하고 관리하는 시스템으로, 타일 기반 맵 데이터, 이벤트 시스템, NPC 배치 등을 포함합니다.

## 맵 데이터 구조

### 맵 타입

#### 문자열 기반 맵

```pascal
MAP_DATA_01: array[0..24] of string = (
  '+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++',
  '+                                                             +',
  '++++++++++                                                    +',
  ...
);
```

**특징**:
- 각 문자열이 맵의 한 행
- 문자 하나가 타일 하나
- ASCII 문자 사용

#### 와이드 문자열 기반 맵

```pascal
MAP_DATA_04W: array[0.....] of widestring = (
  '...',
  ...
);
```

**특징**:
- 한글 등 멀티바이트 문자 지원
- 특수 문자 매핑 테이블 사용

### 맵 설명 구조

```pascal
TMapDesc = record
  idString: string;              // 맵 ID 문자열
  nMapData: integer;             // 맵 데이터 크기
  pMapData: Pstring;              // 맵 데이터 포인터
  nMapDataW: integer;             // 와이드 문자열 맵 데이터 크기
  pMapDataW: Pwidestring;         // 와이드 문자열 맵 데이터 포인터
  nEventData: integer;            // 이벤트 데이터 개수
  pEventData: PMapEventDescarray; // 이벤트 데이터
  nNPCData: integer;              // NPC 데이터 개수
  pNPCData: PTMapNPCDescArray;    // NPC 데이터
  fnTalkProc: TFnTalkProc;        // 대화 처리 함수
  fnEventProc: TFnEventProc;      // 이벤트 처리 함수
  fnChar2MapProc: TFnChar2Map;    // 문자→타일 변환 함수
  fnInitProc: TFnInitProc;        // 초기화 함수
  idUpStairs: integer;            // 위 계단 맵 ID
  xOffUpStairs, yOffUpStairs: integer;  // 위 계단 오프셋
  idDownStairs: integer;          // 아래 계단 맵 ID
  xOffDownStairs, yOffDownStairs: integer; // 아래 계단 오프셋
end;
```

## 맵 ID 시스템

### 맵 ID 상수

```pascal
const
  SCRIPT_MY_APART       = 1;
  SCRIPT_MY_ROOM        = 2;
  SCRIPT_DESERT         = 3;
  SCRIPT_AVEJ_WEST_LV1  = 4;
  SCRIPT_AVEJ_WEST_LV0  = 5;
  SCRIPT_AVEJ_WEST_LV2  = 6;
  SCRIPT_COSTABELLA_LV1 = 7;
  SCRIPT_COSTABELLA_LV2 = 8;
```

### 맵 ID ↔ 문자열 변환

```pascal
function TTileMap.m_String2Id(strId: string): integer
```

**처리**:
- `MAP_DESC` 배열에서 문자열 검색
- 일치하는 인덱스 반환

## 타일 시스템

### 타일 타입

#### 바닥 타일

```pascal
const
  FLOOR_BASE              = 0 * BLOCK_W_PITCH;
  FLOOR_INNER_TILE1       = (FLOOR_BASE+0);
  FLOOR_BOARD_BLOCK       = (FLOOR_BASE+1);
  FLOOR_INNER_TILE2       = (FLOOR_BASE+3);
  FLOOR_GREEN             = (FLOOR_BASE+5);
  FLOOR_BLANK             = (FLOOR_BASE+6);
  ...
```

#### 벽 타일

```pascal
const
  WALL_BASE               = 1 * BLOCK_W_PITCH;
  WALL_ARROW_LEFT         = (WALL_BASE+3);
  WALL_FRAGILE            = (WALL_BASE+9);
  WALL_TRASH1             = (WALL_BASE+10);
  ...
```

#### 문/창문 타일

```pascal
const
  OBJ_DOOR_BASE           = 2 * BLOCK_W_PITCH;
  OBJ_DOOR_WINDOWED_CLOSE = (OBJ_DOOR_BASE+0);
  OBJ_DOOR_WINDOWED_OPEN  = (OBJ_DOOR_BASE+1);
  OBJ_DOOR_CLOSE          = (OBJ_DOOR_BASE+2);
  OBJ_DOOR_OPEN           = (OBJ_DOOR_BASE+3);
  OBJ_DOOR_LOCKED_CLOSE   = (OBJ_DOOR_BASE+4);
  OBJ_DOOR_LOCKED_OPEN    = (OBJ_DOOR_BASE+5);
  OBJ_WINDOW              = (OBJ_DOOR_BASE+8);
```

#### 오브젝트 타일

```pascal
const
  OBJ_BASE                = 3 * BLOCK_W_PITCH;
  OBJ_FLOWERPOT           = (OBJ_BASE+0);
  OBJ_TABLE_V             = (OBJ_BASE+1);
  OBJ_CHAIR_LEFT          = (OBJ_BASE+2);
  OBJ_CABINET             = (OBJ_BASE+3);
  OBJ_TELEVISION          = (OBJ_BASE+9);
  OBJ_BED                 = (OBJ_BASE+8);
  ...
```

#### 계단 타일

```pascal
const
  STAIRS_BASE             = FLOOR_END + 1;
  STAIRS_DOWN_L           = STAIRS_BASE + 0;
  STAIRS_DOWN_R           = STAIRS_BASE + 1;
  STAIRS_UP_L             = STAIRS_BASE + 2;
  STAIRS_UP_R             = STAIRS_BASE + 3;
```

### 타일 세트

```pascal
const
  MOVEABLE_TILE_SET = [FLOOR_BASE..FLOOR_END, 
                       STAIRS_BASE..STAIRS_END, 
                       OBJ_DOOR_OPEN, ...];
  
  TRANSMITABLE_TILE_SET = [FLOOR_BASE..FLOOR_END, 
                           STAIRS_BASE..STAIRS_END, 
                           OBJ_DOOR_WINDOWED_CLOSE, ...];
  
  LOOKABLE_OBJECT_SET = [OBJ_BASE..OBJ_END, 
                          OBJ_DOOR_NAMED_CLOSE];
```

## 문자 → 타일 변환

### 기본 변환 함수

```pascal
function s_DefaultChar2Map(cTemp: char): longword
```

**매핑 예시**:
- `' '` → `FLOOR_INNER_TILE1` (바닥)
- `'+'` → `WALL_BASE + 0` (벽)
- `'*'` → `OBJ_DOOR_CLOSE` (닫힌 문)
- `'8'` → `OBJ_DOOR_OPEN` (열린 문)
- `'N'` → `OBJ_DOOR_NAMED_CLOSE` (이름 있는 문)
- `'#'` → `OBJ_DOOR_WINDOWED_CLOSE` (유리문)
- `'v'` → `OBJ_TELEVISION` (TV)
- `'b'` → `OBJ_BED` (침대)
- `'c'` → `OBJ_CHAIR_LEFT` (의자)
- `'k'` → `OBJ_CABINET` (캐비닛)
- `'U'`, `'u'` → `STAIRS_UP_L/R` (위 계단)
- `'W'`, `'w'` → `STAIRS_DOWN_L/R` (아래 계단)

### 커스텀 변환 함수

일부 맵은 커스텀 변환 함수 사용:

```pascal
fnChar2MapProc: TFnChar2Map
```

**예시**: `Char2MapProc03`, `Char2MapProc04` 등

## 이벤트 데이터

### 이벤트 설명 구조

```pascal
TMapEventDesc = record
  pos: TPoint;           // 맵 위치
  eventType: TEventType; // 이벤트 타입
  id: integer;           // 이벤트 ID
  flag: integer;         // 이벤트 플래그
end;
```

### 이벤트 데이터 예시

```pascal
MAP_EVENT_01: array[0..22] of TMapEventDesc = (
  (pos: (x: 62; y: 13); eventType: etOpen; id: 6; flag: 10),
  (pos: (x: 35; y: 10); eventType: etOpen; id: 1; flag: 11),
  (pos: (x: 44; y: 13); eventType: etOn;   id: 1; flag: 1),
  ...
);
```

## NPC 데이터

### NPC 설명 구조

```pascal
TMapNPCDesc = record
  charType: integer;     // 캐릭터 타입
  pos: TPoint;           // 시작 위치
  name: widestring;      // 이름
end;
```

### NPC 데이터 예시

```pascal
MAP_NPC_01: array[0..2] of TMapNPCDesc = (
  (charType: 0; pos: (x: 60; y: 13); name: ''),  // 주인공
  (charType: 2; pos: (x:  4; y: 20); name: '도서관1'),
  (charType: 3; pos: (x:  6; y: 20); name: '도서관2')
);
```

## 맵 초기화

### 초기화 프로세스

```pascal
constructor TTileMap.Create(mapId: integer; ...)
```

**처리 과정**:
1. 맵 설명 찾기 (`MAP_DESC[mapId]`)
2. 맵 데이터 초기화 (`Init()`)
3. 이벤트 등록 (`RegisterMapEvent()`)
4. NPC 생성 (`CreateCharacter()`)
5. 초기화 프로시저 호출 (`fnInitProc()`)

### 초기화 프로시저

```pascal
procedure InitProc01(const sender: TObject; 
                    prevMapId: integer; 
                    prevPos: TPosition)
```

**용도**:
- 맵별 초기 설정
- 시간 이벤트 등록
- 플레이어 위치 조정
- 맵 상태 초기화

## 맵 전환 시스템

### 계단 기반 전환

#### 위로 가는 계단

```pascal
if tile in [STAIRS_UP_L, STAIRS_UP_R] then begin
  if MAP_DESC[m_.mapId].idUpStairs > 0 then begin
    g_gameMain.SendCommand(GAME_COMMAND_LOAD_SCRIPT_STAIRS, 
                          MAP_DESC[m_.mapId].idUpStairs);
    // 위치 오프셋 적용
    inc(g_tileMap.GetPC.m_pos.x, 
        MAP_DESC[newMapId].xOffDownStairs * BLOCK_W_SIZE);
    inc(g_tileMap.GetPC.m_pos.y, 
        MAP_DESC[newMapId].yOffDownStairs * BLOCK_H_SIZE);
  end;
end;
```

#### 아래로 가는 계단

```pascal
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

### 맵 전환 프로세스

1. **이전 맵 정보 저장**
   - 플레이어 이름
   - 장비
   - 위치 (계단인 경우)

2. **이전 맵 해제**
   ```pascal
   g_tileMap.Free();
   ```

3. **새 맵 생성**
   ```pascal
   g_tileMap := TTileMap.Create(newMapId, prevMapId, prevPosX, prevPosY);
   ```

4. **플레이어 정보 복원**
   ```pascal
   g_tileMap.GetPC.m_name := nameOfPC;
   g_tileMap.GetPC.Equipment := equipment;
   ```

5. **위치 조정**
   - 계단 오프셋 적용
   - 또는 초기화 프로시저에서 처리

## 맵 데이터 파일 구조

### UMapData01.pas 예시

```pascal
unit UMapData01;

interface
uses
  USmUtil, UInventory, UType, UConfig;

// 맵 데이터
const
  MAP_DATA_01: array[0..24] of string = (...);

// 이벤트 데이터
const
  MAP_EVENT_01: array[0..22] of TMapEventDesc = (...);

// NPC 데이터
const
  MAP_NPC_01: array[0..2] of TMapNPCDesc = (...);

// 초기화 프로시저
procedure InitProc01(...);

// 대화 처리 프로시저
procedure TalkData01(...);

// 이벤트 처리 프로시저
function EventData01(...): boolean;

implementation
uses
  UGameMain, UTileMap;
  
// 구현...
end.
```

## 맵 크기 및 제한

### 맵 크기

- **최대 크기**: 제한 없음 (메모리 제한)
- **실제 크기**: 맵 데이터 배열 크기에 따라 결정
- **피치**: 맵 너비와 동일 (메모리 정렬)

### 타일 크기

```pascal
const
  BLOCK_W_SIZE = 28;  // 타일 너비 (픽셀)
  BLOCK_H_SIZE = 32;  // 타일 높이 (픽셀)
  BLOCK_W_GAP  = 28;  // 텍스처 간격
  BLOCK_H_GAP  = 32;  // 텍스처 간격
  BLOCK_W_PITCH = (512 div BLOCK_W_GAP);  // 텍스처 피치
```

## 포팅 시 고려사항

### 맵 데이터 포맷

- **현재**: 컴파일 타임 문자열 배열
- **포팅**: 
  - JSON/YAML 등 외부 파일
  - 또는 게임 엔진의 맵 에디터 포맷 (Tiled, LDtk 등)

### 타일 시스템

- **현재**: 정수 ID 기반
- **포팅**: 
  - 타일셋 시스템 활용
  - 또는 스프라이트 ID 시스템

### 이벤트 시스템

- **현재**: 함수 포인터 기반
- **포팅**: 
  - 스크립트 기반 (Lua, Python 등)
  - 또는 이벤트 데이터 테이블

### 맵 전환

- **현재**: 즉시 전환
- **포팅**: 
  - 페이드 효과 추가
  - 또는 로딩 화면
