# 의존성 분석 문서

## 개요

이 문서는 AVEJ 게임 프로젝트의 외부 의존성과 플랫폼 특정 API 사용 현황을 분석합니다.

## 외부 라이브러리

### Direct3D9 (Direct3D9.pas)

#### 출처
- JEDI 프로젝트 (Joint Endeavor of Delphi Innovators)
- 저작권: JEDI 프로젝트 저작권법 준수

#### 사용 목적
- 3D 그래픽 API 바인딩
- Direct3D9 인터페이스 정의

#### 주요 인터페이스
- `IDirect3D9`
- `IDirect3DDevice9`
- `IDirect3DSurface9`
- `IDirect3DTexture9`
- `TD3DPresentParameters`
- `TD3DCaps9`
- `TD3DDisplayMode`

#### 포팅 시 대체
- OpenGL 3.3+ 바인딩
- Vulkan 바인딩
- Metal 바인딩 (macOS/iOS)
- WebGL (웹)

### JEDI 프로젝트 (jedi.inc)

#### 출처
- JEDI 프로젝트
- 저작권: JEDI 프로젝트 저작권법 준수

#### 사용 목적
- 공통 정의 및 매크로
- 플랫폼 호환성

### Delphi VCL

#### 출처
- Delphi VCL 소스
- 사용 위치: `USmUtil.pas`의 일부 문자열 함수

#### 사용 함수
- 문자열 처리 함수들
- 파일 처리 함수들

## Windows API 의존성

### Windows 핵심 API

#### 윈도우 관리
- `CreateWindow`
- `DestroyWindow`
- `ShowWindow`
- `UpdateWindow`
- `MoveWindow`
- `GetWindowRect`
- `GetClientRect`
- `AdjustWindowRect`
- `RegisterClass`
- `UnregisterClass`
- `DefWindowProc`

#### 메시지 처리
- `GetMessage`
- `PeekMessage`
- `PostMessage`
- `SendMessage`
- `TranslateMessage`
- `DispatchMessage`
- `WaitMessage`
- `PostQuitMessage`

#### 입력 처리
- `GetAsyncKeyState`
- `GetCursorPos`
- `ScreenToClient`
- `VK_HANGUL` (한글 키)

#### IME (Input Method Editor)
- `ImmAssociateContext` (imm32.dll)

#### 파일 시스템
- `FindFirstFile`
- `FindClose`
- `GetWindowsTempPath`
- `CreateFile`
- `ReadFile`
- `WriteFile`
- `CloseHandle`

#### 리소스 관리
- `FindResource`
- `LoadResource`
- `LockResource`
- `UnlockResource`
- `FreeResource`
- `SizeOfResource`

#### 메모리 관리
- `GetMem`
- `FreeMem`
- `ZeroMemory`
- `FillChar`

#### 디버깅
- `OutputDebugString`

### Windows 특정 타입

```pascal
THandle
HWnd
HINST
HDC
TMsg
TWNDCLASS
TRect
TPoint
TWin32FindData
TFileTime
```

## 플랫폼 특정 코드

### Windows 전용 기능

#### 풀스크린 처리
```pascal
if USE_FULLSCREEN then begin
  MoveWindow(hWindow, 10000, 0, 0, 0, TRUE);
  ShowCursor(TRUE);
end;
```

#### 한글 입력
- `VK_HANGUL`: 한글/한자 키
- `imm32.dll`: IME API

#### 파일 경로
```pascal
function GetWindowsTempPath(): string
```
- Windows 임시 디렉토리 사용
- 크로스 플랫폼 시 대체 필요

### 컴파일러 특정 기능

#### 리소스 임베딩
```pascal
{$R netoneto.res}
```
- Windows 리소스 파일
- 다른 플랫폼에서는 다른 방식 필요

#### 조건부 컴파일
```pascal
{$IFDEF _LOAD_FROM_FILE}
  // 파일에서 로딩
{$ELSE}
  // 메모리에서 로딩
{$ENDIF}
```

## 파일 I/O 패턴

### 파일 스트림

#### 읽기 패턴
```pascal
AssignFile(FFile, FileName);
Reset(FFile, 1);
BlockRead(FFile, Buffer, Count, ActualRead);
CloseFile(FFile);
```

#### 쓰기 패턴
```pascal
AssignFile(FFile, FileName);
Rewrite(FFile, 1);
BlockWrite(FFile, Buffer, Count);
CloseFile(FFile);
```

**특징**:
- Pascal 스타일 파일 I/O
- 바이너리 모드 (1바이트 단위)
- 크로스 플랫폼 시 표준 스트림 라이브러리로 대체

## 메모리 관리 패턴

### 할당 패턴

#### 동적 할당
```pascal
GetMem(Result, Size);
FillChar(Result^, Size, 0);
```

#### 배열 할당
```pascal
GetMem(m_pMapData, sizeof(TMapData) * xMapPitch * yMapSize);
ZeroMemory(m_pMapData, sizeof(TMapData) * xMapPitch * yMapSize);
```

### 해제 패턴

#### 명시적 해제
```pascal
FreeMem(pMapData);
```

#### 객체 해제
```pascal
obj.Free();
obj := nil;
```

**특징**:
- 수동 메모리 관리
- 포팅 시 가비지 컬렉터 언어 사용 시 자동 관리

## 문자열 처리

### 문자열 타입

#### Pascal 문자열
```pascal
string  // ANSI 문자열
widestring  // 유니코드 문자열
```

#### 문자 처리
- 인덱스 1부터 시작 (Pascal 관례)
- `Length()`, `Copy()`, `Pos()` 등 사용

**포팅 시**:
- 0 기반 인덱스 언어로 변환 필요
- 또는 문자열 유틸리티 라이브러리 사용

## 수학 함수

### 사용 함수

```pascal
SmSin(Degree: integer): Single
SmCos(Degree: integer): Single
SmAtan(y, x: Extended): Extended
SmSqrt(Value: Single): Single
```

**특징**:
- 각도 기반 (도 단위)
- 자체 구현 또는 시스템 함수 사용

**포팅 시**:
- 표준 수학 라이브러리 사용
- 라디안 기반으로 변환 고려

## 예외 처리

### 예외 클래스

```pascal
EAvejError = class
  m_message: string;
end;

EAvejD3D = class(EAvejError);
```

**사용**:
- Direct3D 초기화 실패 시
- 리소스 로딩 실패 시

**포팅 시**:
- 언어별 예외 처리 메커니즘 사용
- 또는 에러 코드 반환 방식

## 포팅 시 대체 방안

### Windows API

| Windows API | 크로스 플랫폼 대체 |
|------------|-------------------|
| CreateWindow | SDL2, GLFW, 또는 게임 엔진 윈도우 시스템 |
| GetMessage | 게임 엔진 이벤트 루프 |
| GetAsyncKeyState | 게임 엔진 입력 시스템 |
| GetWindowsTempPath | 표준 경로 라이브러리 |
| FindResource | 게임 엔진 리소스 시스템 |

### Direct3D9

| Direct3D9 | 대체 |
|----------|------|
| IDirect3D9 | OpenGL, Vulkan, Metal, WebGL |
| IDirect3DDevice9 | 그래픽 컨텍스트 |
| IDirect3DTexture9 | 텍스처 객체 |
| D3DPresentParameters | 렌더링 설정 |

### 파일 I/O

| Pascal I/O | 대체 |
|-----------|------|
| AssignFile/Reset | 표준 파일 스트림 |
| BlockRead/BlockWrite | read/write 함수 |
| 파일 타입 | FILE* 또는 스트림 객체 |

### 메모리 관리

| Pascal 메모리 | 대체 |
|--------------|------|
| GetMem/FreeMem | malloc/free 또는 new/delete |
| 수동 관리 | 가비지 컬렉터 (가능한 경우) |

### 문자열 처리

| Pascal 문자열 | 대체 |
|--------------|------|
| string | std::string (C++), String (C#/Java) |
| widestring | std::wstring (C++), string (UTF-8) |
| 인덱스 1부터 | 인덱스 0부터 변환 |

## 의존성 제거 전략

### 1. 추상화 레이어

- 그래픽 API 추상화
- 입력 시스템 추상화
- 파일 시스템 추상화
- 윈도우 시스템 추상화

### 2. 게임 엔진 활용

- 게임 엔진이 제공하는 추상화 사용
- 플랫폼 특정 코드 최소화

### 3. 표준 라이브러리

- C 표준 라이브러리
- C++ 표준 라이브러리
- 언어별 표준 라이브러리

## 라이선스 고려사항

### JEDI 프로젝트

- **라이선스**: JEDI 프로젝트 저작권법
- **대응**: 라이선스 확인 및 준수 필요

### Origin사 타일 리소스

- **저작권**: Origin사
- **대응**: 타일 리소스 교체 필요 또는 라이선스 확인

### Delphi VCL

- **라이선스**: Delphi VCL 라이선스
- **대응**: 사용 함수 재구현 또는 라이선스 확인
