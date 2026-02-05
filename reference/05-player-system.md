# 플레이어 시스템 분석

## 개요

플레이어 시스템은 게임 내 모든 캐릭터(주인공, NPC, 투사체 등)를 관리하는 시스템입니다. 클래스 상속을 통해 다양한 엔티티 타입을 지원합니다.

## 클래스 계층 구조

### 전체 계층도

```mermaid
graph TB
    PlayerBase[TPlayerBase<br/>기본 데이터]
    Player[TPlayer<br/>기본 기능]
    MainPlayer[TMainPlayer<br/>주인공]
    NonPlayer[TNonPlayer<br/>NPC]
    Bullet[TBullet<br/>투사체]
    Homming[THomming<br/>호밍 미사일]
    
    PlayerBase --> Player
    Player --> MainPlayer
    Player --> NonPlayer
    NonPlayer --> Bullet
    NonPlayer --> Homming
```

## TPlayerBase 클래스

### 기본 데이터 구조

```pascal
TPlayerBase = class
  m_playerType: integer;        // 캐릭터 타입 ID
  m_hTexture: integer;          // 텍스처 핸들
  m_pos: TPoint;                // 위치 (픽셀 단위)
  m_face: integer;              // 얼굴 ID
  m_face_dir: TFaceDir;         // 방향
  m_face_inc: integer;          // 얼굴 애니메이션 인덱스
  m_space: TPoint;              // 충돌 영역 크기
  m_move_inc: integer;          // 이동 속도
  m_ani_pattern: integer;       // 애니메이션 패턴 ID
  m_ani_pattern_inc: integer;   // 애니메이션 패턴 인덱스
  m_name: string[16];           // 이름
  m_equipment: array[0..0] of TItem;  // 장비
  m_ability: TPlayerAbility;    // 능력치
  m_max_ability: TPlayerAbility; // 최대 능력치
  m_param: TPlayerParameter;    // 파라미터 (HP, MP, GOLD)
  m_max_param: TPlayerParameter; // 최대 파라미터
end;
```

### 능력치 시스템

```pascal
TPlayerAbility = record
  STR: longint;  // Strength - 힘, 물리 공격력
  INT: longint;  // Intelligence - 지능, 마법 공격력
  DEX: longint;  // Dexterity - 민첩, 회피율
  CHA: longint;  // Charm - 매력, NPC 호감도
  LUC: longint;  // Luck - 운, 크리티컬 확률
end;
```

**능력치 생성**:
- 주인공: 45 + Random(11) (45~55 범위)
- NPC: 기본값 100

### 파라미터 시스템

```pascal
TPlayerParameter = record
  HP: longint;    // 현재 체력
  MP: longint;    // 현재 마나
  GOLD: longint;  // 골드
end;
```

## TPlayer 클래스

### 기본 기능

#### 이동 시스템

```pascal
function Move(dx, dy: integer; turnFace: boolean = TRUE): boolean
```

**처리 과정**:
1. 방향 전환 (turnFace가 true인 경우)
2. 이동 테스트 (`m_MoveTest`)
3. 충돌 해결 (대각선 이동 시 X/Y 분리)
4. 타일 변경 감지 및 On 이벤트 체크
5. 위치 업데이트

#### 방향 시스템

```pascal
TFaceDir = (
  fdDown,   // 아래
  fdRight,  // 오른쪽
  fdUp,     // 위
  fdLeft,   // 왼쪽
  fdNone,   // 방향 없음
  fdCW,     // 시계 방향 회전
  fdCCW     // 반시계 방향 회전
);
```

**방향 전환**:
```pascal
procedure TurnFace(faceDir: TFaceDir)
```

**방향 벡터**:
```pascal
function GetFacedVector(): TVector
```

**벡터 변환** (플레이어 방향 기준):
```pascal
function ConvertFacedVector(vector: TVector): TVector
```

#### 충돌 감지

```pascal
function m_MoveTest(x, y: integer): boolean
```

**체크 항목**:
1. 4개 모서리 타일의 이동 가능 여부
2. 다른 플레이어와의 충돌 (거리 기반)
3. 맵 경계 체크

**충돌 영역**:
- `m_space.x`, `m_space.y`: 충돌 박스 크기
- 기본값: BLOCK_W_SIZE/2, BLOCK_H_SIZE/2

#### 위치 관리

```pascal
function GetTilePos(): TPoint
```

**타일 위치 계산**:
- 픽셀 좌표를 타일 좌표로 변환
- `x div BLOCK_W_SIZE`, `y div BLOCK_H_SIZE`

**워프 기능**:
```pascal
procedure Warp(x, y: integer; face: TFaceDir = fdNone)
procedure WarpOnTile(x, y: integer; face: TFaceDir = fdNone)
```

#### 렌더링

```pascal
procedure Display(lighten: longword = 255)
```

**렌더링 프로세스**:
1. 화면 좌표 계산 (`GetDisplayAxis`)
2. 애니메이션 패턴 적용 (`s_ApplyFaceAnime`)
3. 투명도 계산 (HP가 음수인 경우)
4. 텍스처 렌더링 (`DrawImageEx`)

**애니메이션**:
- `m_face`: 기본 얼굴 ID
- `m_ani_pattern`: 애니메이션 패턴 ID
- `g_refAnime`: 전역 애니메이션 틱
- 패턴 문자열로 애니메이션 정의 (예: 'AAAABAAAAC')

## TMainPlayer 클래스

### 주인공 전용 기능

#### 입력 처리

```pascal
procedure DoAction(refTime: longint)
```

**처리 내용**:
1. 키보드 입력 읽기 (`GetAsyncKeyState`)
2. 이동 방향 계산 (방향키)
3. 가속 처리 (Ctrl 키)
4. 이동 실행 (`Move`)
5. 얼굴 애니메이션 업데이트

**입력 키**:
- `VK_UP`: 위로 이동
- `VK_DOWN`: 아래로 이동
- `VK_LEFT`: 왼쪽으로 이동
- `VK_RIGHT`: 오른쪽으로 이동
- `VK_CONTROL`: 가속 (이동 속도 2배)

#### 렌더링

```pascal
procedure Display(lighten: longword = 255)
```

**추가 기능**:
- 방향 표시 마커 렌더링
- `g_hObject` 텍스처 사용
- 방향별 다른 마커 이미지

## TNonPlayer 클래스

### NPC 기능

#### 시야 시스템

```pascal
function m_IsSeen(x1, y1: integer; x2, y2: integer; 
                 var nReached: integer): boolean
```

**체크 방법**:
- 3개 점으로 시야 체크 (중심, 좌측, 우측)
- `IsMyEyesReached` 함수 사용
- 시야에 따라 밝기 조절 (0~255)

#### 렌더링

```pascal
procedure Display(lighten: longword = 255)
```

**특징**:
- 시야에 따라 밝기 조절
- 플레이어가 보이지 않으면 렌더링하지 않음

#### AI 로직

```pascal
procedure DoAction(refTime: longint)
```

**기본 AI**:
- 얼굴 애니메이션 업데이트
- 타입별 특수 행동

## TBullet 클래스

### 투사체 기능

#### 데이터 구조

```pascal
TBullet = class(TNonPlayer)
  m_realPos: TPosDouble;        // 실수 위치
  m_direction: TVectorDouble;   // 이동 방향 벡터
end;
```

#### 목적지 설정

```pascal
procedure SetDestination(dx, dy: double)
```

**설정**:
- 초기 위치 저장
- 방향 벡터 설정

#### 이동 처리

```pascal
procedure DoAction(refTime: longint)
```

**처리**:
1. 부모 클래스 AI 실행
2. 이동 가능 여부 체크
3. 실수 위치 업데이트
4. 정수 위치 변환
5. 충돌 시 생존 플래그 해제

## THomming 클래스

### 호밍 미사일 기능

#### 데이터 구조

```pascal
THomming = class(TNonPlayer)
  m_realPos: TPosDouble;    // 실수 위치
  m_target: TPlayer;        // 목표 플레이어
  m_velocity: double;       // 속도
end;
```

#### 목표 설정

```pascal
procedure SetDestination(const target: TPlayer; velocity: double)
```

**설정**:
- 목표 플레이어 지정
- 속도 설정

#### 호밍 처리

```pascal
procedure DoAction(refTime: longint)
```

**처리**:
1. 목표까지의 각도 계산 (`SmAtan`)
2. 각도 기반 이동 벡터 계산 (`SmCos`, `SmSin`)
3. 속도 적용
4. 이동 실행
5. 충돌 시 생존 플래그 해제

## 캐릭터 생성 시스템

### 팩토리 함수

#### 오브젝트 생성

```pascal
function CreateObject(charaType: integer; xPos, yPos: integer; 
                     name: widestring = ''): TPlayer
```

**캐릭터 타입**:
- `0`: 주인공 (TMainPlayer)
- `1-7`: 일반 NPC (TNonPlayer)
- `ENEMY_FIRE` ($40): 적 NPC
- `QAZ_FIRE_BALL` ($41): 투사체 (TBullet)
- `QAZ_FIRE_BALL2` ($42): 호밍 미사일 (THomming)

#### 캐릭터 생성

```pascal
function CreateCharacter(charaType: integer; xPos, yPos: integer; 
                        name: widestring = ''): TPlayer
```

**차이점**:
- 타일 좌표를 픽셀 좌표로 변환
- `CreateObject` 호출

### 초기화 프로세스

1. **클래스 인스턴스 생성**
2. **텍스처 할당** (`m_hTexture := g_hTexture`)
3. **얼굴 설정** (`s_GetFaceIndex`)
4. **기본 속성 설정**:
   - 방향: fdDown
   - 충돌 영역: BLOCK_W_SIZE/2, BLOCK_H_SIZE/2
   - 이동 속도: PLAYER_MOVE_INC
5. **능력치 초기화**:
   - 주인공: 랜덤 (45~55)
   - NPC: 기본값 100
6. **파라미터 초기화**:
   - HP, MP: 100
   - GOLD: 0
7. **위치 설정**
8. **이름 설정**

## 애니메이션 시스템

### 얼굴 애니메이션

#### 얼굴 인덱스

```pascal
function s_GetFaceIndex(id: integer): integer
```

**테이블**:
- `FACE_TABLE`: 일반 캐릭터 (0~7)
- `ENEMY_FACE_TABLE`: 적 캐릭터

#### 애니메이션 적용

```pascal
function s_ApplyFaceAnime(refTime: longword; face: integer; 
                         var count: integer): integer
```

**애니메이션 패턴**:
- 문자열 배열로 정의 (예: 'AAAABAAAAC')
- 각 문자는 애니메이션 프레임 인덱스
- `refTime`과 `count`로 순환

**패턴 예시**:
```pascal
ANIME_TABLE: array[0..pred(MAX_FACE)] of string = (
  'AAAABAAAAC',  // 패턴 0
  'AAAAAABAC',   // 패턴 1
  'BBBAAAC',     // 패턴 2
  ...
);
```

### 이동 애니메이션

- `m_face_inc`: 얼굴 애니메이션 인덱스
- 이동 중: 빠른 속도 (10틱마다)
- 정지 중: 느린 속도 (20틱마다)

## 생존 관리

### 생존 플래그

```pascal
property IsAlive: boolean read m_isAlive
```

**사용**:
- 투사체: 충돌 시 false로 설정
- NPC: HP가 0 이하일 때 false
- 정리: `ArrangePlayer()`에서 제거

### 정리 시스템

```pascal
procedure TTileMap.ArrangePlayer()
```

**처리**:
- 모든 플레이어 순회
- `IsAlive`가 false인 경우 제거
- 메모리 해제

## 저장/로드 시스템

### 저장 데이터

```pascal
function TPlayerBase.SaveData(var outFile: TSmWriteFileStream): boolean
```

**저장 내용**:
1. `m_playerType`
2. `m_space`
3. `m_ani_pattern`
4. `m_pos`
5. `m_face`
6. `m_face_dir`
7. `m_name` (길이 + 문자열)
8. `m_ability`
9. `m_max_ability`
10. `m_param`
11. `m_max_param`

### 로드 데이터

```pascal
function TPlayerBase.LoadData(var inFile: TSmReadFileStream): boolean
```

**로드 순서**:
- 저장 순서와 동일
- 문자열 길이 먼저 읽고 할당

## 포팅 시 고려사항

### 클래스 계층

- **현재**: 상속 기반 OOP
- **포팅**: 
  - ECS (Entity Component System) 패턴 고려
  - 또는 기존 상속 구조 유지

### 위치 시스템

- **현재**: 정수 픽셀 좌표
- **포팅**: 
  - 부동소수점 좌표 사용 권장
  - 또는 정수 좌표 유지 (성능)

### 애니메이션

- **현재**: 문자열 패턴 기반
- **포팅**: 
  - 스프라이트 시트 기반 애니메이션
  - 또는 애니메이션 클립 시스템

### AI 시스템

- **현재**: 간단한 스크립트 기반
- **포팅**: 
  - 행동 트리 (Behavior Tree)
  - 또는 상태 머신 (State Machine)
