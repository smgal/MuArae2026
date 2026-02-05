# 데이터 구조 및 저장 포맷 분석

## 개요

이 문서는 AVEJ 게임에서 사용되는 주요 데이터 구조와 저장 파일 포맷을 상세히 분석합니다.

## 기본 데이터 타입

### 위치 및 벡터

```pascal
TPoint = record
  x, y: integer;
end;

TVector = record
  dx, dy: longint;
end;

TPosDouble = record
  x, y: double;
end;

TVectorDouble = record
  dx, dy: double;
end;
```

### 방향

```pascal
TFaceDir = (
  fdDown,   // 아래 (0)
  fdRight,  // 오른쪽 (1)
  fdUp,     // 위 (2)
  fdLeft,   // 왼쪽 (3)
  fdNone,   // 방향 없음 (4)
  fdCW,     // 시계 방향 회전 (5)
  fdCCW     // 반시계 방향 회전 (6)
);
```

## 플레이어 데이터 구조

### 능력치

```pascal
TPlayerAbility = record
  STR: longint;  // 힘 (4 bytes)
  INT: longint;  // 지능 (4 bytes)
  DEX: longint;  // 민첩 (4 bytes)
  CHA: longint;  // 매력 (4 bytes)
  LUC: longint;  // 운 (4 bytes)
end;
// 총 20 bytes
```

### 파라미터

```pascal
TPlayerParameter = record
  HP: longint;    // 현재 체력 (4 bytes)
  MP: longint;    // 현재 마나 (4 bytes)
  GOLD: longint;  // 골드 (4 bytes)
end;
// 총 12 bytes
```

### 플레이어 기본 데이터

```pascal
TPlayerBase 저장 데이터:
  m_playerType: integer;        // 4 bytes
  m_space: TPoint;              // 8 bytes
  m_ani_pattern: integer;       // 4 bytes
  m_pos: TPoint;                // 8 bytes
  m_face: integer;              // 4 bytes
  m_face_dir: TFaceDir;         // 4 bytes (enum)
  m_name: (length: integer) + (string data)  // 4 + (length * 2) bytes
  m_ability: TPlayerAbility;    // 20 bytes
  m_max_ability: TPlayerAbility; // 20 bytes
  m_param: TPlayerParameter;    // 12 bytes
  m_max_param: TPlayerParameter; // 12 bytes
// 총: 약 100 + (이름 길이 * 2) bytes
```

## 아이템 데이터 구조

### TItem

```pascal
TItem = record
  itemId: longword;  // 아이템 ID (4 bytes)
  aux1: longword;    // 보조 데이터 1 (4 bytes)
  aux2: longword;    // 보조 데이터 2 (4 bytes)
end;
// 총 12 bytes
```

**사용 예시**:
- 일반 아이템: `itemId`만 사용
- 책: `itemId = ITEM_BOOK`, `aux1 = 책 ID`
- 열쇠: `itemId = ITEM_KEY`, `aux1/aux2 = 좌표`

### TInventoryItem

```pascal
TInventoryItem = record
  entry: TItem;      // 12 bytes
  count: integer;    // 4 bytes
end;
// 총 16 bytes
```

## 맵 데이터 구조

### 맵 헤더

```pascal
TTileMapHeader = record
  xMapSize: integer;      // 맵 너비 (4 bytes)
  yMapSize: integer;      // 맵 높이 (4 bytes)
  xMapPitch: integer;     // 맵 피치 (4 bytes)
  mapId: integer;         // 맵 ID (4 bytes)
  maxEvent: integer;      // 최대 이벤트 수 (4 bytes)
  maxTimeEvent: integer;  // 최대 시간 이벤트 수 (4 bytes)
  timeEvent: array[0..pred(MAX_TIME_EVENT)] of TTimeEvent; // 10 * 8 = 80 bytes
end;
// 총: 약 104 bytes
```

### 타일 데이터

```pascal
TMapData = record
  tile: longword;   // 타일 ID (4 bytes)
  event: TEvent;    // 이벤트 정보 (4 bytes)
end;
// 총 8 bytes per tile
```

### 이벤트 구조

```pascal
TEvent = record
  case longword of
    0: (value: longword);           // 전체 값
    1: (_id: word;                   // 이벤트 리스트 ID (2 bytes)
        _type: byte;                 // 이벤트 타입 (1 byte)
        _count: byte);               // 이벤트 개수 (1 byte)
end;
// 총 4 bytes
```

**비트 구조**:
```
[31..16] [15..8] [7..0]
  _id     _type   _count
```

### 이벤트 데이터

```pascal
TMapEventData = record
  mapPos: TPoint;        // 맵 위치 (8 bytes)
  eventType: TEventType; // 이벤트 타입 (4 bytes, enum)
  eventFlag: integer;    // 이벤트 플래그 (4 bytes)
  id: integer;           // 이벤트 ID (4 bytes)
end;
// 총 20 bytes
```

### 시간 이벤트

```pascal
TTimeEvent = record
  eventTick: longword;  // 실행 틱 (4 bytes)
  eventId: integer;     // 이벤트 ID (4 bytes)
end;
// 총 8 bytes
```

## 저장 파일 포맷

### 파일 위치

```
Windows 임시 디렉토리 + 'tempsav02.data'
```

### 저장 파일 구조

```
[이벤트 플래그] (s_eventFlag)
[맵 헤더] (TTileMapHeader)
[맵 데이터] (TMapData 배열, xMapPitch * yMapSize 개)
[이벤트 리스트 블록들]
[플레이어 데이터들]
[인벤토리 데이터]
```

### 상세 저장 포맷

#### 1. 이벤트 플래그

```pascal
s_eventFlag: record
  nameCognizing: array[1..MAX_MAP_DESC] of TSbyte;  // 7 bytes
  gameTag: array[1..MAX_MAP_DESC] of TSbyte;        // 7 bytes
  mapTag: array[1..MAX_MAP_DESC] of TSbyte;         // 7 bytes
end;
// 총 21 bytes
```

#### 2. 맵 헤더

```pascal
TTileMapHeader 구조 그대로 저장
// 약 104 bytes
```

#### 3. 맵 데이터

```pascal
TMapData 배열 전체 저장
크기: sizeof(TMapData) * xMapPitch * yMapSize
```

#### 4. 이벤트 리스트

**저장 형식**:
```
[DATA_EXIST] (1 byte)  // 블록 존재 플래그
  [이벤트 데이터들]
    [DATA_EXIST] (1 byte)  // 이벤트 존재 플래그
    [TMapEventData] (20 bytes)
    또는
    [DATA_EMPTY] (1 byte)  // 빈 슬롯
  ... (최대 MAX_EVENT_LIST_BLOCK = 100개)
[DATA_EXIST] 또는 [DATA_EMPTY]  // 다음 블록 여부
```

**특징**:
- 연결 리스트 구조
- 각 블록마다 존재 플래그
- 빈 슬롯은 DATA_EMPTY로 표시

#### 5. 플레이어 데이터

**저장 형식**:
```
for each player (0..MAX_PLAYER-1):
  [DATA_EXIST or playerType] (1 byte)  // 존재 플래그 + 타입
  [TPlayerBase 데이터] (약 100+ bytes)
  또는
  [DATA_EMPTY] (1 byte)  // 플레이어 없음
```

**플래그**:
- `DATA_EXIST` ($80): 플레이어 존재
- 하위 7비트: 플레이어 타입

#### 6. 인벤토리 데이터

```pascal
m_isModified: boolean;  // 1 byte
m_nItem: integer;        // 4 bytes
m_itemList: array[0..m_nItem-1] of TInventoryItem;  // m_nItem * 16 bytes
```

## 타일 타입 상수

### 바닥 타일 범위

```pascal
FLOOR_BASE = 0 * BLOCK_W_PITCH;  // 0
FLOOR_END = 1 * BLOCK_W_PITCH - 1 - 4;  // 약 14
```

### 벽 타일 범위

```pascal
WALL_BASE = 1 * BLOCK_W_PITCH;  // 약 18
WALL_END = 2 * BLOCK_W_PITCH - 1;  // 약 35
```

### 문 타일 범위

```pascal
OBJ_DOOR_BASE = 2 * BLOCK_W_PITCH;  // 약 36
OBJ_DOOR_END = 3 * BLOCK_W_PITCH - 1;  // 약 53
```

### 오브젝트 타일 범위

```pascal
OBJ_BASE = 3 * BLOCK_W_PITCH;  // 약 54
OBJ_END = OBJ_PILLAR;  // 약 75
```

### 계단 타일

```pascal
STAIRS_BASE = FLOOR_END + 1;  // 약 15
STAIRS_END = 1 * BLOCK_W_PITCH - 1;  // 약 17
```

## 이벤트 플래그 시스템

### 플래그 타입

```pascal
TSbyte = set of byte;  // 256비트 플래그 세트
```

### 플래그 용도

1. **nameCognizing**: NPC 이름 인식 여부
   - 인덱스: NPC ID
   - 사용: 대화 시 이름 표시 여부

2. **gameTag**: 게임 전체 상태 플래그
   - 인덱스: 플래그 ID
   - 사용: 게임 진행 상태

3. **mapTag**: 맵별 이벤트 플래그
   - 인덱스: 이벤트 플래그 ID
   - 사용: 이벤트 발생 여부

## 저장 파일 크기 추정

### 최소 크기

- 이벤트 플래그: 21 bytes
- 맵 헤더: 104 bytes
- 작은 맵 (50x50): 50 * 50 * 8 = 20,000 bytes
- 이벤트 리스트: 약 100 bytes
- 플레이어 (1명): 약 100 bytes
- 인벤토리: 약 50 bytes

**총**: 약 20,375 bytes (약 20 KB)

### 최대 크기

- 큰 맵 (200x200): 200 * 200 * 8 = 320,000 bytes
- 많은 이벤트: 약 10,000 bytes
- 플레이어 (50명): 약 5,000 bytes
- 인벤토리: 약 1,000 bytes

**총**: 약 336,000 bytes (약 328 KB)

## 데이터 직렬화

### 저장 프로세스

1. **이벤트 플래그 저장**
   ```pascal
   outFile.Write(s_eventFlag, sizeof(s_eventFlag));
   ```

2. **맵 헤더 저장**
   ```pascal
   outFile.Write(m_, sizeof(m_));
   ```

3. **맵 데이터 저장**
   ```pascal
   outFile.Write(m_pMapData^, sizeof(TMapData) * xMapPitch * yMapSize);
   ```

4. **이벤트 리스트 저장**
   - 연결 리스트 순회
   - 각 블록마다 존재 플래그 저장
   - 각 이벤트마다 존재 플래그 + 데이터 저장

5. **플레이어 데이터 저장**
   - 각 플레이어마다 존재 플래그 + 타입 저장
   - 존재하는 경우 TPlayerBase 데이터 저장

6. **인벤토리 데이터 저장**
   ```pascal
   g_inventory.SaveData(outFile);
   ```

### 로드 프로세스

1. **이벤트 플래그 로드**
2. **맵 헤더 로드**
3. **맵 데이터 할당 및 로드**
4. **이벤트 리스트 복원**
   - 연결 리스트 재구성
   - 동적 할당
5. **플레이어 데이터 로드**
   - 플레이어 생성
   - 데이터 로드
6. **인벤토리 데이터 로드**

## 데이터 검증

### 체크섬

**현재**: 체크섬 없음
**포팅 시**: 체크섬 추가 권장

### 버전 관리

**현재**: 버전 정보 없음
**포팅 시**: 버전 헤더 추가 권장

## 포팅 시 고려사항

### 저장 포맷

- **현재**: 바이너리 직렬화
- **포팅**: 
  - JSON/YAML 등 텍스트 포맷 고려
  - 또는 바이너리 포맷 유지 (성능)
  - 버전 관리 추가
  - 체크섬 추가

### 엔디안

- **현재**: 리틀 엔디안 (Windows)
- **포팅**: 
  - 크로스 플랫폼 시 엔디안 변환 필요
  - 또는 텍스트 포맷 사용

### 호환성

- **현재**: Delphi 특정 바이너리 포맷
- **포팅**: 
  - 기존 저장 파일 호환성 고려
  - 또는 마이그레이션 도구 제공
