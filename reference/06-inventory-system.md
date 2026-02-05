# 인벤토리 시스템 분석

## 개요

인벤토리 시스템은 게임 내 아이템을 관리하는 시스템으로, 아이템 추가/제거/검색 기능을 제공하며 다양한 아이템 타입을 지원합니다.

## 클래스 구조

### TInventory 클래스

```pascal
TInventory = class
private
  m_isModified: boolean;      // 수정 여부 플래그
  m_nItem: integer;           // 아이템 개수
  m_itemList: array[0..pred(MAX_NUMOF_ITEM)] of TInventoryItem;  // 아이템 리스트
end;
```

### 데이터 구조

#### TItem

```pascal
TItem = record
  itemId: longword;  // 아이템 ID
  aux1: longword;    // 보조 데이터 1 (책 ID, 메모 ID 등)
  aux2: longword;    // 보조 데이터 2 (키 좌표 등)
end;
```

#### TInventoryItem

```pascal
TInventoryItem = record
  entry: TItem;      // 아이템 정보
  count: integer;    // 개수
end;
```

## 아이템 타입 시스템

### 기본 아이템

```pascal
const
  ITEM_NONE        = 0;
  ITEM_TV_REMOCON  = 1;   // TV 리모컨
  ITEM_MY_ROOM_KEY = 2;   // 내 방 열쇠
  ITEM_UNKNOWN_KEY = 3;   // 알 수 없는 열쇠
  ITEM_REG_FORM_MT = 4;   // 미완성 등록 양식
  ITEM_REG_FORM    = 5;   // 등록 양식
  ITEM_GUARANTEE   = 6;   // 보증서
  ITEM_KEY         = 7;   // 열쇠 (일반)
  ITEM_BOOK        = 8;   // 책
  ITEM_POSTER      = 9;   // 포스터
  ITEM_MEMO        = 10;  // 메모
  ITEM_PYRO_BOMB   = 11;  // 파이로 폭탄
  ITEM_WISKEY      = 12;  // 위스키
  ITEM_AIR_GUN     = 13;  // 에어 건
```

### 책 아이템

```pascal
const
  ITEM_BOOK_DEAD_WORLD   = 1;  // 죽은 세계의 아키텍처
  ITEM_BOOK_LIBRARY_NOTE = 2;  // 도서관 노트
  ITEM_BOOK_ORZ_DIARY    = 3;  // 오르즈의 일기
  ITEM_BOOK_RENDERZ      = 4;  // 렌더즈
  ITEM_BOOK_DERIKUS      = 5;  // 데리쿠스
  ITEM_BOOK_ALBIREO      = 6;  // 알비레오
```

**사용법**:
- `TItem.itemId = ITEM_BOOK`
- `TItem.aux1 = ITEM_BOOK_DEAD_WORLD` (책 ID)

### 포스터 아이템

```pascal
const
  ITEM_POSTER_JR = 1;  // 점프 레볼루션 포스터
```

**사용법**:
- `TItem.itemId = ITEM_POSTER`
- `TItem.aux1 = ITEM_POSTER_JR` (포스터 ID)

### 메모 아이템

```pascal
const
  ITEM_MEMO_MY_MESSAGE     = 1;  // 제작자 메시지
  ITEM_MEMO_AIR_GUN_MANUAL = 2; // 에어 건 매뉴얼
  ITEM_MEMO_PROCRETE       = 3; // 프로크리트
```

**특수 메모**:
```pascal
const
  ITEM_MEMO_START_MESSAGE = $10000001;  // 시작 메시지
  ITEM_MEMO_HELP_MESSAGE = $10000002;   // 도움말 메시지
```

**사용법**:
- `TItem.itemId = ITEM_MEMO`
- `TItem.aux1 = ITEM_MEMO_MY_MESSAGE` (메모 ID)

### 열쇠 아이템

**특수 처리**:
- `TItem.itemId = ITEM_KEY`
- `TItem.aux1`, `aux2`: 열쇠 좌표 (문 위치)
- 이름에 좌표 표시: `<QWER>` 형식

## 아이템 관리 기능

### 아이템 추가

```pascal
function Add(item: byte; aux1: byte = 0; aux2: byte = 0; 
             count: smallint = 1): boolean
```

**처리 과정**:
1. 동일한 아이템 검색 (`IsIdenticalItem`)
2. 발견 시 개수 증가 (최대 `MAX_COUNTOF_ITEM`)
3. 미발견 시 새 항목 추가
4. `m_isModified` 플래그 설정

**제한사항**:
- 최대 아이템 종류: `MAX_NUMOF_ITEM` (50개)
- 최대 개수: `MAX_COUNTOF_ITEM` (100개)

### 아이템 제거

```pascal
function Remove(item: byte; aux1: byte = 0; aux2: byte = 0): boolean
```

**처리 과정**:
1. 동일한 아이템 검색
2. 개수 감소
3. 개수가 0이 되면 `m_Pack()` 호출하여 정리
4. `m_isModified` 플래그 설정

### 아이템 검색

```pascal
function Search(item: byte; aux1: byte = 0; aux2: byte = 0): boolean
function Search(item: TItem): boolean
```

**용도**:
- 인벤토리에 특정 아이템이 있는지 확인
- 장비 유효성 검사에 사용

### 아이템 정리

```pascal
procedure m_Pack()
```

**처리**:
- 개수가 0인 항목 제거
- 배열을 앞으로 당김
- `m_nItem` 감소

## 아이템 이름 시스템

### 이름 생성

```pascal
function m_GetItemName(item: longword; aux1: longword; aux2: longword): widestring
```

**처리 과정**:
1. 기본 아이템 이름 테이블에서 조회
2. 특수 아이템 처리:
   - `ITEM_KEY`: 좌표 추가 (`<QWER>` 형식)
   - `ITEM_BOOK`: 책 이름 추가 (`<책이름>` 형식)
   - `ITEM_POSTER`: 포스터 이름 추가
   - `ITEM_MEMO`: 메모 이름 추가

### 이름 테이블

```pascal
ITEM_NAME_TABLE: array[VALID_ITEM_SET] of widestring = (
  '없음',
  'TV 리모컨',
  '내 방의 열쇠',
  '알 수 없는 열쇠',
  ...
);
```

### 좌표 인코딩

```pascal
function AxisToHex(a1, a2: byte): widestring
```

**인코딩**:
- 16진수를 문자로 변환
- 테이블: 'QWERTYUIOPASDFGH'
- 예: `aux1=0x12, aux2=0x34` → `"QWER"`

## 아이템 목록 가져오기

### 이름 목록

```pascal
function GetItemName(out nameList: array of widestring; 
                    out countList: array of TInventoryItem): integer
```

**반환값**:
- 아이템 개수 (없음 포함)
- 첫 번째 항목은 항상 "없음" (ITEM_NONE)

**사용 예시**:
- 상태 표시 영역에 아이템 목록 표시
- 장비 선택 UI

## 장비 시스템

### 장비 관리

```pascal
property Equipment: TItem read m_equipment[0] write m_equipment[0]
```

**위치**:
- `TPlayer.m_equipment[0]`: 현재 장비 중인 아이템

**장비 변경**:
```pascal
procedure m_ChangeEquipment(isDownward: boolean)
```

**처리**:
1. 현재 장비 인덱스 찾기
2. 다음/이전 아이템 선택
3. 플레이어 장비 업데이트
4. 상태 표시 업데이트

## 저장/로드 시스템

### 저장 데이터

```pascal
function SaveData(var outFile: TSmWriteFileStream): boolean
```

**저장 내용**:
1. `m_isModified` (boolean)
2. `m_nItem` (integer)
3. `m_itemList` (배열, `m_nItem` 개만큼)

### 로드 데이터

```pascal
function LoadData(var inFile: TSmReadFileStream): boolean
```

**로드 순서**:
- 저장 순서와 동일

## 아이템 사용 시스템

### 아이템별 사용 처리

게임 로직에서 아이템 사용 시:

```pascal
case g_tileMap.GetPC.Equipment.itemId of
  ITEM_NONE, ITEM_KEY:
    // 기본 액션 (문 열기 등)
  ITEM_TV_REMOCON:
    // TV 찾기 및 제어
  ITEM_REG_FORM_MT:
    // 등록 양식 작성
  ITEM_BOOK:
    // 책 읽기
  ITEM_POSTER:
    // 포스터 보기
  ITEM_MEMO:
    // 메모 읽기
end;
```

## 포팅 시 고려사항

### 데이터 구조

- **현재**: 배열 기반 리스트
- **포팅**: 
  - 동적 배열 또는 리스트 사용
  - 또는 해시맵으로 빠른 검색

### 아이템 타입

- **현재**: 상수 기반 ID
- **포팅**: 
  - 열거형 (enum) 사용
  - 또는 아이템 데이터 테이블

### 저장 포맷

- **현재**: 바이너리 직렬화
- **포팅**: 
  - JSON/YAML 등 텍스트 포맷 고려
  - 또는 바이너리 포맷 유지 (성능)
