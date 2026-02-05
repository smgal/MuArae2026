# 대화 시스템 분석

## 개요

대화 시스템은 플레이어와 NPC 간의 상호작용을 처리하는 시스템으로, 한글 입력을 지원하며 키워드 기반 대화 시스템을 사용합니다.

## 포커스 시스템 (UFocus.pas)

### 포커스 타입

```pascal
TFocusType = (
  ftDisable,  // 비활성화
  ftLook,     // 관찰
  ftSearch,   // 검색
  ftTalk,     // 대화
  ftEnemy     // 적
);
```

### 클래스 계층

```
CFocus (추상 클래스)
├─ t_type: TFocusType
├─ t_selected: integer
├─ t_lockedPos: TPoint
├─ Looking() [abstract]
└─ LookingMore() [abstract]

CFocusLook (CFocus)
├─ Looking() [구현: 방향 기반 오브젝트 탐색]
└─ LookingMore() [구현: 다음 방향으로 탐색]

CFocusSearch (CFocus)
├─ Looking() [구현: 검색 가능한 오브젝트 탐색]
└─ LookingMore() [구현: 다음 방향으로 탐색]

CFocusTalk (CFocus)
├─ m_isAccepted: boolean
├─ m_personList: array[0..pred(MAX_PERSON_LIST)]
├─ Looking() [구현: NPC 탐색]
└─ LookingMore() [구현: 다음 NPC로 이동]

CFocusEnemy (CFocus)
└─ Looking() [구현: 적 탐색]
```

## 관찰 시스템 (CFocusLook)

### 탐색 벡터

```pascal
LOOK_VECTOR_TABLE: array[0..pred(MAX_LOOK_VECTOR_TABLE)] of TVector = (
  (dx: 0; dy: 1),   // 바로 앞
  (dx: 0; dy: 2),   // 앞 2칸
  (dx: 1; dy: 1),   // 오른쪽 앞
  (dx: 1; dy: 2),   // 오른쪽 앞 2칸
  (dx: 2; dy: 2),   // 오른쪽 앞 대각선
  (dx: 2; dy: 1)    // 오른쪽 앞 1칸
);
```

### 탐색 프로세스

```pascal
function CFocusLook.Looking(): integer
```

**처리 과정**:
1. 현재 선택된 벡터로 타일 확인
2. 관찰 가능한 오브젝트인지 체크 (`LOOKABLE_OBJECT_SET`)
3. 시야 체크 (`IsSeen`)
4. 읽기 이벤트 확인 (`QueryReadingEvent`)
5. 오브젝트 이름 표시
6. 발견 시 위치 저장 및 반환

**특징**:
- 플레이어 방향 기준으로 벡터 변환
- 시계 방향으로 탐색
- 한 바퀴 돌면 종료

## 검색 시스템 (CFocusSearch)

### 탐색 벡터

```pascal
SEARCH_VECTOR_TABLE: array[0..pred(MAX_SEARCH_VECTOR_TABLE)] of TVector = (
  (dx: 0; dy: 1),   // 바로 앞
  (dx: 1; dy: 1)    // 오른쪽 앞
);
```

### 탐색 프로세스

```pascal
function CFocusSearch.Looking(): integer
```

**처리 과정**:
1. 관찰과 유사한 프로세스
2. 검색 이벤트 확인 (`QuerySearchEvent`)
3. 검색 가능 여부 표시

**특수 생성자**:
```pascal
constructor Create(lockedPos: TPoint)
```
- 특정 위치에서 검색 시작
- Look에서 Search로 전환 시 사용

## 대화 시스템 (CFocusTalk)

### NPC 탐색

```pascal
procedure CFocusTalk.m_SearchPerson()
```

**처리 과정**:
1. 플레이어 주변 NPC 검색 (반경 3타일)
2. 시야 체크 (`IsSeen`)
3. 거리 기준 정렬 (버블 정렬)
4. `m_personList`에 저장

**제한사항**:
- 최대 `MAX_PERSON_LIST` (50명)
- 거리 제한: `BLOCK_W_SIZE * 3`

### 대화 시작

```pascal
function CFocusTalk.Looking(): integer
```

**처리**:
1. 선택된 NPC 이름 표시
2. 이름 인식 여부 확인 (`QueryNameOfPerson`)
3. 인식되지 않으면 "이름을 모르는 사람" 표시

### 대화 수락

```pascal
procedure m_StartTalking(personId: integer)
```

**처리**:
1. `IsAccepted` 플래그 설정
2. 입력 영역 초기화
3. 인사말 전송 (`KEYWORD_GREETING`)

### 대화 처리

#### 입력 처리

```pascal
// UGameMain.pas의 ProcKeyDown에서 처리
if assigned(m_focus) and (m_focus.FocusType = ftTalk) and 
   ((m_focus as CFocusTalk).IsAccepted) then begin
  // 한글 입력 처리
  g_smIme.ProcKeyUp(key, ...);
  g_inputArea.InputQuery(g_smIme.wComplete, g_smIme.wComposite);
end;
```

#### 대화 전송

```pascal
if key = VK_RETURN then begin
  g_tileMap.TalkTo(m_focus.selected, 
                   g_smIme.wComplete + g_smIme.wComposite);
  g_smIme.Reset();
end;
```

### 대화 종료

```pascal
procedure m_EndTalking(personId: integer)
```

**처리**:
1. 입력 영역 초기화
2. `IsAccepted` 플래그 해제
3. 포커스 제거

## 한글 입력 시스템 (USmIme.pas)

### 입력 모드

```pascal
TInputMode = (
  INPUTMODE_ENG,  // 영문 모드
  INPUTMODE_HAN   // 한글 모드
);
```

### 키 매핑

```pascal
KEY_MAPPING: array[0..25, 0..3] of integer
```

**구조**:
- 첫 번째 인덱스: 알파벳 (a-z)
- 두 번째 인덱스: 
  - [0]: 소문자 자음
  - [1]: 대문자 자음
  - [2]: 소문자 모음
  - [3]: 대문자 모음

**예시**:
- 'a': 자음 6 (ㄱ)
- 'A': 자음 6 (ㄱ)
- 'q': 자음 7 (ㄴ)
- 'w': 모음 17 (ㅏ)

### 자모 조합

#### 유니코드 생성

```pascal
function MAKE_UNICODE(SM1, SM2, SM3: integer): widechar
```

**공식**:
```
unicode = $AC00 + SM1 * (28 * 21) + SM2 * 28 + SM3
```

- SM1: 초성 (0~18)
- SM2: 중성 (0~20)
- SM3: 종성 (0~27)

#### 입력 처리

```pascal
procedure ProcKeyUp(key: word; Shift: TShiftState)
```

**처리 과정**:
1. 키를 자모로 변환 (`ConvToIndex`)
2. 자음/모음 판별
3. 조합 상태 확인:
   - 초성만 있음
   - 초성 + 중성
   - 초성 + 중성 + 종성
4. 완성형/조합형 문자열 관리

### 문자열 상태

```pascal
property wComplete: widestring   // 완성된 문자열
property wComposite: widestring  // 조합 중인 문자열
```

**예시**:
- 입력: "ㅎ", "ㅏ", "ㄴ" → `wComposite = "한"`
- Space/Enter: `wComplete += wComposite`, `wComposite = ""`

## 대화 처리 시스템

### 대화 함수

각 맵 데이터 파일에 대화 처리 함수가 정의됨:

```pascal
procedure TalkData01(personalId: integer; 
                    const question: widestring; 
                    const fullInput: widestring = '')
```

**파라미터**:
- `personalId`: NPC ID
- `question`: 키워드 (처음 4자, 소문자)
- `fullInput`: 전체 입력 문자열

### 키워드 처리

```pascal
procedure TTileMap.TalkTo(personalId: integer; question: widestring)
```

**처리 과정**:
1. 공백 제거
2. 소문자 변환
3. 길이 제한 (KEYWORD_LIMIT = 4)
4. 대화 함수 호출

### 키워드 상수

```pascal
const
  KEYWORD_GREETING = '.@rz';  // 인사말 (특수 키워드)
  KEYWORD_BYE      = '';      // 작별 인사
```

## 텍스트 영역 시스템 (UTextArea.pas)

### 텍스트 영역 구조

```pascal
TTextArea = class
  m_display: integer;        // 렌더 타겟 텍스처
  m_offset: TPoint;           // 화면 위치
  m_extent: TExtent;         // 영역 크기
  m_cursor: TPoint;          // 텍스트 커서
  m_textColor: longword;     // 텍스트 색상
  m_fillColor: longword;     // 배경 색상
  m_isScroll: boolean;       // 스크롤 여부
end;
```

### 텍스트 렌더링

#### 렌더링 프로세스

1. **렌더 타겟 설정**
   ```pascal
   g_d3Device.SetRenderTarget(m_display);
   ```

2. **텍스트 작성**
   ```pascal
   procedure WriteLn(s: TSmString = ''; textColor: TTextColor = tcNormal)
   ```

3. **자동 줄바꿈**
   - 영역 너비 초과 시 자동 줄바꿈
   - 한글은 2바이트 문자로 처리

4. **스크롤 처리**
   - 영역 높이 초과 시 스크롤
   - 링 버퍼 방식

5. **화면 출력**
   ```pascal
   g_d3Device.DrawImage(m_offset.x, m_offset.y, m_display, ...);
   ```

### 입력 영역 (TInputArea)

#### 특수 기능

```pascal
TInputArea = class(TTextArea)
  m_fCaretView: boolean;           // 커서 표시 여부
  m_completeString: widestring;     // 완성된 문자열
  m_incompleteString: widestring;   // 조합 중인 문자열
end;
```

#### 커서 표시

```pascal
procedure ToggleCaret()
```

**표시 방식**:
- 조합 중인 문자열: 반전 표시
- 빈 상태: 커서 블록 표시
- 20틱마다 토글 (깜빡임)

#### 입력 쿼리

```pascal
procedure InputQuery(complete: widestring; incomplete: widestring = '')
```

**표시**:
- 완성된 문자열: 일반 색상
- 조합 중인 문자열: 반전 또는 커서

## 책/메모 시스템 (UBook.pas)

### 책 클래스 계층

```
TItemBook (추상 클래스)
├─ m_name: string
├─ m_type: TItemBookType
├─ m_page_begin: integer
├─ m_page_end: integer
├─ m_page_current: integer
├─ m_line_current: integer
├─ Reset()
├─ GetString() [abstract]
└─ Page, MaxPage, Name [property]

TItemBookDeadWorld (TItemBook)
TItemBookOrzDiary (TItemBook)
TItemBookLibraryNote (TItemBook)
TItemBookRenderz (TItemBook)
TItemBookDERIKUS (TItemBook)
TItemBookAlbireo (TItemBook)

TItemMemo (TItemBook)
├─ TItemBookStartMessage
├─ TItemBookHelpMessage
├─ TItemBookMyMessage
├─ TItemBookAirGunManual
└─ TItemBookPROCRETE
```

### 책 읽기 프로세스

```pascal
procedure m_ReadBook(book: longword; var page: integer)
```

**처리**:
1. 책 인스턴스 생성 (`TItemBookCreator`)
2. 페이지 설정
3. 텍스트 영역 클리어
4. 책 이름 및 페이지 정보 표시
5. 페이지 내용 렌더링
6. 게임 모드 변경 (`gmReadBook`)

### 페이지 네비게이션

**키 입력**:
- `VK_RETURN`, `VK_SPACE`, `VK_NEXT`: 다음 페이지
- `VK_PRIOR`: 이전 페이지
- `VK_ESCAPE`: 책 닫기

## 포팅 시 고려사항

### 한글 입력

- **현재**: 자체 구현 IME
- **포팅**: 
  - 시스템 IME 활용
  - 또는 웹 기반이면 브라우저 IME 사용

### 대화 시스템

- **현재**: 키워드 기반 스크립트
- **포팅**: 
  - 대화 트리 시스템
  - 또는 대화 스크립트 파일 (JSON/YAML)

### 텍스트 렌더링

- **현재**: 비트맵 폰트
- **포팅**: 
  - 시스템 폰트 (TTF/OTF)
  - 또는 벡터 폰트 렌더링

### 입력 처리

- **현재**: Windows 메시지 기반
- **포팅**: 
  - 게임 엔진의 입력 시스템
  - 또는 크로스 플랫폼 입력 라이브러리
