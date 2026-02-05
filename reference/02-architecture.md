# AVEJ 게임 아키텍처 분석

## 전체 아키텍처 개요

AVEJ 게임은 전형적인 게임 루프 아키텍처를 따르며, Direct3D9을 사용한 2D 렌더링과 이벤트 기반 게임 로직으로 구성되어 있습니다.

## 아키텍처 다이어그램

```mermaid
graph TB
    subgraph "Application Layer"
        Main[mu_arae.dpr<br/>윈도우 메시지 처리]
    end
    
    subgraph "Game Logic Layer"
        GameMain[UGameMain<br/>게임 루프 관리]
        TileMap[UTileMap<br/>맵 및 이벤트 관리]
        Player[UPlayer<br/>플레이어/NPC 관리]
        Inventory[UInventory<br/>아이템 관리]
        Focus[UFocus<br/>포커스 시스템]
    end
    
    subgraph "Rendering Layer"
        D3D9[USmD3D9<br/>Direct3D9 래퍼]
        D3D9Ex[USmD3D9Ex<br/>이미지 로딩]
        TextArea[UTextArea<br/>텍스트 렌더링]
        Hangul[USmHangul<br/>한글 렌더링]
    end
    
    subgraph "Input Layer"
        IME[USmIme<br/>한글 입력 처리]
    end
    
    subgraph "Resource Layer"
        ResMgr[USmResManager<br/>리소스 스트림]
        Resource[UResource<br/>리소스 데이터]
        ResString[UResString<br/>텍스트 리소스]
    end
    
    subgraph "Data Layer"
        MapData[UMapData*.pas<br/>맵 데이터]
        Book[UBook<br/>책/메모 데이터]
    end
    
    subgraph "Utility Layer"
        Util[USmUtil<br/>유틸리티]
        Config[UConfig<br/>설정 상수]
        TypeDef[UType<br/>타입 정의]
    end
    
    Main --> GameMain
    GameMain --> TileMap
    GameMain --> Player
    GameMain --> Inventory
    GameMain --> Focus
    GameMain --> D3D9
    GameMain --> TextArea
    
    TileMap --> MapData
    TileMap --> Player
    TileMap --> Focus
    
    Player --> D3D9
    Focus --> TextArea
    TextArea --> D3D9
    TextArea --> Hangul
    
    GameMain --> IME
    IME --> TextArea
    
    D3D9Ex --> D3D9
    D3D9Ex --> ResMgr
    ResMgr --> Resource
    
    Book --> ResString
    Inventory --> Book
    
    GameMain --> Util
    TileMap --> Config
    Player --> Config
    Focus --> Config
```

## 모듈 구조 및 의존성

### 1. 메인 프로그램 레이어

#### mu_arae.dpr
- **역할**: 프로그램 진입점, 윈도우 생성 및 메시지 루프
- **의존성**: Windows API, USmUtil, UGameMain, UConfig
- **주요 기능**:
  - 윈도우 클래스 등록
  - 메시지 처리 (WM_CHAR, WM_KEYDOWN, WM_KEYUP, WM_GAME_COMMAND 등)
  - 게임 메인 인스턴스 생성 및 실행

### 2. 게임 로직 레이어

#### UGameMain.pas
- **역할**: 게임의 핵심 로직 및 상태 관리
- **의존성**: 
  - USmD3D9, USmD3D9Ex (렌더링)
  - UTileMap (맵 관리)
  - UPlayer (플레이어 관리)
  - UFocus (포커스 시스템)
  - UInventory (인벤토리)
  - UTextArea (텍스트 표시)
  - USmIme (입력 처리)
- **주요 클래스**: `TGameMain`
- **주요 기능**:
  - 게임 루프 (Update/Render)
  - 입력 처리
  - 게임 모드 관리 (gmGame, gmInventory, gmReadBook, gmPressAnyKey)
  - 렌더링 파이프라인 제어

#### UTileMap.pas
- **역할**: 타일맵 데이터 관리 및 이벤트 시스템
- **의존성**: USmUtil, USmResManager, UPlayer, UType, UConfig
- **주요 클래스**: `TTileMap`
- **주요 기능**:
  - 타일맵 데이터 로딩 및 관리
  - 타일 충돌 감지 (IsMoveable, IsWall, Istransmitable)
  - 이벤트 시스템 (On, Open, Read, Search, Action, Time)
  - 맵 전환 처리
  - 플레이어 배치 및 관리

#### UPlayer.pas
- **역할**: 플레이어 및 NPC 엔티티 관리
- **의존성**: Windows, USmD3D9, USmUtil, USmResManager, UInventory, UType, UConfig
- **주요 클래스 계층**:
  ```
  TPlayerBase
    └─ TPlayer
        ├─ TMainPlayer (주인공)
        ├─ TNonPlayer (NPC)
        │   ├─ TBullet (투사체)
        │   └─ THomming (호밍 미사일)
  ```
- **주요 기능**:
  - 플레이어 이동 및 방향 전환
  - 충돌 감지
  - 애니메이션 처리
  - 능력치 시스템 (STR, INT, DEX, CHA, LUC)

#### UInventory.pas
- **역할**: 아이템 관리 시스템
- **의존성**: Windows, USmResManager
- **주요 클래스**: `TInventory`
- **주요 기능**:
  - 아이템 추가/제거/검색
  - 아이템 타입별 관리 (일반, 책, 포스터, 메모)
  - 저장/로드

#### UFocus.pas
- **역할**: 포커스 시스템 (Look, Search, Talk, Enemy)
- **의존성**: Windows, UPlayer, UResString, UType, UConfig
- **주요 클래스 계층**:
  ```
  CFocus (추상 클래스)
    ├─ CFocusLook (관찰)
    ├─ CFocusSearch (검색)
    ├─ CFocusTalk (대화)
    └─ CFocusEnemy (적)
  ```
- **주요 기능**:
  - 방향 기반 오브젝트 탐색
  - NPC 탐색 및 선택
  - 포커스 상태 관리

### 3. 렌더링 레이어

#### USmD3D9.pas
- **역할**: Direct3D9 API 래퍼
- **의존성**: Windows, Direct3D9, USmUtil
- **주요 클래스 계층**:
  ```
  TGfxDevice (추상 클래스)
    └─ TD3DDevice (Direct3D9 구현)
  ```
- **주요 기능**:
  - Direct3D9 디바이스 초기화 및 관리
  - 텍스처 생성 및 관리
  - 렌더링 상태 관리 (블렌딩 모드, 클리핑 등)
  - 기본 렌더링 프리미티브 (이미지, 폴리곤, 라인 등)

#### USmD3D9Ex.pas
- **역할**: Direct3D9 확장 기능 (이미지 로딩)
- **의존성**: Windows, USmResManager, USmD3D9, USmUtil, UConfig
- **주요 기능**:
  - BMP/JPEG 이미지 로딩
  - 타일 이미지 로딩
  - 메모리에서 이미지 로딩
  - 그림자 생성

#### UTextArea.pas
- **역할**: 텍스트 영역 렌더링 및 관리
- **의존성**: Windows, USmD3D9, USmHangul, USmUtil, UConfig
- **주요 클래스**:
  - `TTextArea`: 일반 텍스트 영역
  - `TInputArea`: 입력 영역 (TTextArea 상속)
- **주요 기능**:
  - 텍스트 렌더링 (한글 지원)
  - 텍스트 스크롤
  - 입력 커서 표시
  - 이미지 삽입

#### USmHangul.pas
- **역할**: 한글 렌더링 시스템
- **의존성**: 없음 (순수 유틸리티)
- **주요 기능**:
  - 유니코드 한글을 자모 단위로 분해
  - 자모 기반 글리프 렌더링
  - 한글 조합형 처리

### 4. 입력 레이어

#### USmIme.pas
- **역할**: 한글 IME (Input Method Editor) 처리
- **의존성**: Windows
- **주요 클래스**: `TSmIme`
- **주요 기능**:
  - 한글 입력 모드 전환 (영문/한글)
  - 자모 조합 처리
  - 완성형/조합형 문자열 관리

### 5. 리소스 레이어

#### USmResManager.pas
- **역할**: 리소스 스트림 관리
- **의존성**: Windows
- **주요 클래스**:
  ```
  TSmStream (추상 클래스)
    ├─ TSmReadFileStream (파일 읽기)
    ├─ TSmWriteFileStream (파일 쓰기)
    ├─ TSmResourceStream (Windows 리소스)
    └─ TSmMemoryStream (메모리 스트림)
  ```
- **주요 기능**:
  - 파일 스트림 관리
  - Windows 리소스 스트림 관리
  - 메모리 스트림 관리

#### UResource.pas
- **역할**: 임베딩된 리소스 데이터 정의
- **의존성**: 없음
- **주요 내용**:
  - 타일 이미지 데이터 (pResTile1bit)
  - 오브젝트 이미지 데이터 (pResObject)
  - 한글 폰트 이미지 데이터 (pResHan1bit)
  - JPEG 이미지 데이터 (pResJumpRevolution 등)

#### UResString.pas
- **역할**: 게임 내 텍스트 리소스 정의
- **의존성**: 없음
- **주요 내용**:
  - 책 내용 (RES_STRING_ORZ_DIARY, RES_STRING_DEAD_WORLD 등)
  - 메모 내용 (RES_STRING_MY_MESSAGE, RES_STRING_PROCRETE 등)
  - 시스템 메시지 (RES_PERSON_NOT_FOUND, RES_OBJECT_NOT_FOUND 등)

### 6. 데이터 레이어

#### UMapData*.pas
- **역할**: 각 맵의 데이터 정의
- **의존성**: USmUtil, UInventory, UType, UConfig
- **주요 내용**:
  - 맵 타일 데이터 (문자열 배열)
  - 맵 이벤트 데이터 (TMapEventDesc 배열)
  - NPC 데이터 (TMapNPCDesc 배열)
  - 맵 초기화 프로시저 (InitProc*)
  - 대화 처리 프로시저 (TalkData*)
  - 이벤트 처리 프로시저 (EventData*)

#### UBook.pas
- **역할**: 책/메모 시스템
- **의존성**: Windows, UResString, UInventory, UType
- **주요 클래스**:
  ```
  TItemBook (추상 클래스)
    ├─ TItemBookDeadWorld
    ├─ TItemBookOrzDiary
    ├─ TItemBookLibraryNote
    ├─ TItemBookRenderz
    ├─ TItemBookDERIKUS
    ├─ TItemBookAlbireo
    └─ TItemMemo (메모 타입)
        ├─ TItemBookStartMessage
        ├─ TItemBookHelpMessage
        ├─ TItemBookMyMessage
        ├─ TItemBookAirGunManual
        └─ TItemBookPROCRETE
  ```
- **주요 기능**:
  - 책/메모 페이지 관리
  - 텍스트 리소스 접근

### 7. 유틸리티 레이어

#### USmUtil.pas
- **역할**: 공통 유틸리티 함수
- **의존성**: Windows
- **주요 기능**:
  - 수학 함수 (Sin, Cos, Atan, Sqrt)
  - 문자열 처리
  - 파일 처리
  - 디버그 로깅

#### UConfig.pas
- **역할**: 게임 설정 상수 및 타일 정의
- **의존성**: 없음
- **주요 내용**:
  - 화면 설정 (SCREEN_WIDTH, SCREEN_HEIGHT 등)
  - 타일 크기 및 블록 설정
  - 타일 타입 상수 (FLOOR_*, WALL_*, OBJ_* 등)
  - 색상 설정

#### UType.pas
- **역할**: 공통 타입 정의
- **의존성**: Windows
- **주요 타입**:
  - TVector, TPosition
  - TFaceDir (방향)
  - TEventType (이벤트 타입)
  - TMapDesc (맵 설명)
  - 함수 포인터 타입 (TFnTalkProc, TFnEventProc 등)

## 데이터 흐름

### 게임 루프 흐름

```mermaid
sequenceDiagram
    participant Main as mu_arae.dpr
    participant GameMain as UGameMain
    participant TileMap as UTileMap
    participant Player as UPlayer
    participant D3D9 as USmD3D9
    participant TextArea as UTextArea
    
    Main->>GameMain: Init()
    GameMain->>D3D9: Init()
    GameMain->>TileMap: Create()
    GameMain->>Player: Create()
    
    loop 게임 루프
        Main->>GameMain: Run()
        GameMain->>GameMain: m_ProcAction()
        GameMain->>TileMap: CheckTimeEvent()
        GameMain->>Player: DoAction()
        GameMain->>TileMap: ArrangePlayer()
        
        GameMain->>GameMain: m_ProcDisplay()
        GameMain->>D3D9: BeginScene()
        GameMain->>TileMap: 타일 렌더링
        GameMain->>Player: Display()
        GameMain->>TextArea: Flush()
        GameMain->>D3D9: EndScene()
        GameMain->>D3D9: Flush()
    end
```

### 입력 처리 흐름

```mermaid
sequenceDiagram
    participant Main as mu_arae.dpr
    participant GameMain as UGameMain
    participant IME as USmIme
    participant Focus as UFocus
    participant TileMap as UTileMap
    participant TextArea as UTextArea
    
    Main->>GameMain: ProcKeyDown()
    
    alt 대화 모드
        GameMain->>IME: ProcKeyUp()
        IME-->>GameMain: wComplete, wComposite
        GameMain->>TextArea: InputQuery()
    else 일반 모드
        GameMain->>GameMain: m_SelectAction()
        alt 포커스 생성
            GameMain->>Focus: CreateFocus()
            Focus->>TileMap: Looking()
            Focus->>TextArea: WriteLn()
        else 액션 수행
            GameMain->>GameMain: m_OnAction()
            GameMain->>TileMap: CheckActionEvent()
        end
    end
```

### 이벤트 처리 흐름

```mermaid
sequenceDiagram
    participant Player as UPlayer
    participant TileMap as UTileMap
    participant MapData as UMapData*
    participant GameMain as UGameMain
    
    Player->>TileMap: Move()
    TileMap->>TileMap: CheckOnEvent()
    
    alt 이벤트 발생
        TileMap->>TileMap: GetMapEvent()
        TileMap->>MapData: fnEventProc()
        MapData->>GameMain: SendCommand()
        GameMain->>GameMain: ProcGameCommand()
        alt 맵 전환
            GameMain->>TileMap: Free()
            GameMain->>TileMap: Create(newMap)
        end
    end
```

## 클래스 계층 구조

### 플레이어 클래스 계층

```
TPlayerBase
├─ m_playerType: integer
├─ m_hTexture: integer
├─ m_pos: TPoint
├─ m_face: integer
├─ m_face_dir: TFaceDir
├─ m_name: string[16]
├─ m_ability: TPlayerAbility
├─ m_param: TPlayerParameter
└─ LoadData/SaveData

TPlayer (TPlayerBase)
├─ m_isAlive: boolean
├─ Move()
├─ TurnFace()
├─ GetFacedVector()
├─ Display()
└─ DoAction() [abstract]

TMainPlayer (TPlayer)
└─ DoAction() [구현: 키보드 입력 처리]

TNonPlayer (TPlayer)
├─ m_IsSeen()
└─ DoAction() [구현: AI 로직]

TBullet (TNonPlayer)
├─ m_realPos: TPosDouble
├─ m_direction: TVectorDouble
└─ DoAction() [구현: 직선 이동]

THomming (TNonPlayer)
├─ m_realPos: TPosDouble
├─ m_target: TPlayer
├─ m_velocity: double
└─ DoAction() [구현: 호밍 이동]
```

### 포커스 클래스 계층

```
CFocus (추상)
├─ t_type: TFocusType
├─ t_selected: integer
├─ t_lockedPos: TPoint
├─ Looking() [abstract]
└─ LookingMore() [abstract]

CFocusLook (CFocus)
└─ Looking() [구현: 방향 기반 오브젝트 탐색]

CFocusSearch (CFocus)
└─ Looking() [구현: 검색 가능한 오브젝트 탐색]

CFocusTalk (CFocus)
├─ m_isAccepted: boolean
├─ m_personList: array
└─ Looking() [구현: NPC 탐색]

CFocusEnemy (CFocus)
└─ Looking() [구현: 적 탐색]
```

### 렌더링 클래스 계층

```
TGfxDevice (추상)
├─ Init()
├─ Done()
├─ CreateImage()
├─ DrawImage()
├─ BeginScene()
├─ EndScene()
└─ Flush()

TD3DDevice (TGfxDevice)
├─ m_pD3D: IDirect3D9
├─ m_pD3DDevice: IDirect3DDevice9
└─ [Direct3D9 구현]
```

### 텍스트 영역 클래스 계층

```
TTextArea
├─ m_display: integer (렌더 타겟)
├─ m_cursor: TPoint
├─ Write()
├─ WriteLn()
├─ Clear()
└─ Flush()

TInputArea (TTextArea)
├─ m_completeString: widestring
├─ m_incompleteString: widestring
├─ m_fCaretView: boolean
├─ InputQuery()
└─ ToggleCaret()
```

## 메모리 관리

### 할당 패턴
- **동적 할당**: `AllocMem()` 사용 (USmUtil)
- **타일맵 데이터**: 동적 할당 (`GetMem`)
- **이벤트 리스트**: 연결 리스트 구조로 동적 할당
- **텍스처**: Direct3D9이 관리

### 해제 패턴
- **명시적 해제**: `Free()` 메서드 호출
- **FreeMem()**: 동적 할당된 메모리 해제
- **예외 처리**: EAvejD3D 예외로 리소스 정리

## 스레드 모델

- **단일 스레드**: 모든 게임 로직이 메인 스레드에서 실행
- **메시지 루프**: Windows 메시지 루프 기반
- **WM_IDLE**: 게임 루프 트리거

## 저장/로드 시스템

### 저장 포맷
- **바이너리 포맷**: 구조체 직렬화
- **저장 위치**: Windows 임시 디렉토리 (`tempsav02.data`)
- **저장 내용**:
  1. 이벤트 플래그 (s_eventFlag)
  2. 맵 헤더 (TTileMapHeader)
  3. 맵 데이터 (TMapData 배열)
  4. 맵 이벤트 리스트 (연결 리스트)
  5. 플레이어 데이터 (TPlayerBase)
  6. 인벤토리 데이터 (TInventory)

### 로드 프로세스
1. 파일 스트림 생성
2. 이벤트 플래그 로드
3. 맵 헤더 로드
4. 맵 데이터 할당 및 로드
5. 이벤트 리스트 복원
6. 플레이어 데이터 로드
7. 인벤토리 데이터 로드
