# 리소스 관리 시스템 분석

## 개요

리소스 관리 시스템은 게임에 필요한 모든 리소스(이미지, 텍스트, 데이터)를 로딩하고 관리하는 시스템입니다.

## 리소스 스트림 시스템 (USmResManager.pas)

### 클래스 계층

```
TSmStream (추상 클래스)
├─ IsAvailable: Boolean
├─ Read(var Buffer; Count: Longint) [abstract]
├─ Seek(Offset: Longint; Origin: Word) [abstract]
└─ Position: Longint [abstract]

TSmReadFileStream (TSmStream)
├─ FFile: file
├─ Create(fileName: string)
└─ Read() [구현]

TSmWriteFileStream (TSmReadFileStream)
└─ Write(var Buffer; Count: Longint)

TSmResourceStream (TSmStream)
├─ FMemory: Pointer
├─ FSize: Longint
├─ FPosition: Longint
├─ HResInfo: HRSRC
├─ HGlobal: THandle
├─ Create(Instance, ResName, ResType)
└─ Read() [구현]

TSmMemoryStream (TSmResourceStream)
└─ Create(pMemory: pointer; size: integer)
```

### 파일 스트림

#### 읽기 스트림

```pascal
constructor TSmReadFileStream.Create(const FileName: string)
```

**처리**:
1. 파일 할당 (`AssignFile`)
2. 파일 열기 (`Reset`)
3. `IsAvailable` 플래그 설정

**사용 예시**:
- 저장 파일 로딩
- 외부 리소스 파일 로딩

#### 쓰기 스트림

```pascal
constructor TSmWriteFileStream.Create(const FileName: string)
```

**처리**:
- 파일 쓰기 모드로 열기 (`Rewrite`)

**사용 예시**:
- 게임 저장

### 리소스 스트림

#### Windows 리소스

```pascal
constructor TSmResourceStream.Create(Instance: THandle; 
                                     const ResName: string; 
                                     ResType: PChar)
```

**처리 과정**:
1. 리소스 찾기 (`FindResource`)
2. 리소스 로드 (`LoadResource`)
3. 메모리 잠금 (`LockResource`)
4. 크기 가져오기 (`SizeOfResource`)

**사용 예시**:
- 임베딩된 리소스 접근
- 실행 파일 내 리소스

### 메모리 스트림

```pascal
constructor TSmMemoryStream.Create(pMemory: pointer; size: integer)
```

**용도**:
- 메모리에서 직접 데이터 읽기
- 임베딩된 리소스 데이터 접근

## 리소스 데이터 (UResource.pas)

### 임베딩된 리소스

#### 타일 이미지

```pascal
pResTile1bit: array[0.....] of byte
```

**특징**:
- 1비트 비트맵 데이터
- 타일 시트 이미지
- 메모리에 임베딩

#### 오브젝트 이미지

```pascal
pResObject: array[0.....] of byte
```

**특징**:
- 컬러 키 지원 ($0000FF)
- 오브젝트 스프라이트

#### 한글 폰트 이미지

```pascal
pResHan1bit: array[0.....] of byte
```

**특징**:
- 1비트 비트맵 폰트
- 한글 자모 글리프

#### JPEG 이미지

```pascal
pResJumpRevolution: array[0.....] of byte
```

**특징**:
- JPEG 압축 이미지
- 포스터 등에 사용

### 리소스 로딩

#### 파일에서 로딩

```pascal
{$IFDEF _LOAD_FROM_FILE}
  g_hTexture := LoadTile(g_d3Device, './tiles1bit.bmp');
  g_hObject := LoadD3DBitmapEx(g_d3Device, './object.bmp', $0000FF);
  g_fontImage := LoadD3DBitmap(g_d3Device, './han1bit.bmp');
{$ENDIF}
```

#### 메모리에서 로딩

```pascal
{$ELSE}
  g_hTexture := LoadTileFromMemory(g_d3Device, 
                                   @pResTile1bit, 
                                   sizeof(pResTile1bit));
  g_hObject := LoadD3DBitmapExFromMemory(g_d3Device, 
                                         @pResObject, 
                                         sizeof(pResObject), 
                                         $0000FF);
  g_fontImage := LoadD3DBitmapFromMemory(g_d3Device, 
                                          @pResHan1bit, 
                                          sizeof(pResHan1bit));
{$ENDIF}
```

## 텍스트 리소스 (UResString.pas)

### 리소스 문자열 구조

```pascal
TWideStringSet = record
  wstrLen: integer;        // 문자열 개수
  wstrData: Pwidestring;   // 문자열 배열 포인터
end;
```

### 책 리소스

#### 오르즈의 일기

```pascal
RES_STRING_ORZ_DIARY: array[low(RES_STRING_ORZ_DIARY_PAGE)..
                           high(RES_STRING_ORZ_DIARY_PAGE)] of TWideStringSet
```

**구조**:
- 22페이지
- 각 페이지는 문자열 배열
- 페이지별로 다른 내용

#### 죽은 세계의 아키텍처

```pascal
RES_STRING_DEAD_WORLD: array[low(RES_STRING_DEAD_WORLD_PAGE)..
                            high(RES_STRING_DEAD_WORLD_PAGE)] of TWideStringSet
```

**구조**:
- 9페이지
- 게임 내 서적

### 메모 리소스

#### 시작 메시지

```pascal
RES_STRING_START_MESSAGE: array[low(RES_STRING_START_MESSAGE_PAGE)..
                                high(RES_STRING_START_MESSAGE_PAGE)] of TWideStringSet
```

**내용**:
- 게임 정보
- 제작자 정보
- 웹사이트 및 이메일

#### 도움말 메시지

```pascal
RES_STRING_HELP_MESSAGE: array[low(RES_STRING_HELP_MESSAGE_PAGE)..
                              high(RES_STRING_HELP_MESSAGE_PAGE)] of TWideStringSet
```

**내용**:
- 게임 조작법
- 키 설명

### 시스템 메시지

#### 메시지 배열

```pascal
RES_PERSON_NOT_FOUND: array[0..pred(MAX_RES_PERSON_NOT_FOUND)] of widestring
RES_OBJECT_NOT_FOUND: array[0..pred(MAX_RES_OBJECT_NOT_FOUND)] of widestring
RES_OBJECT_NOT_INTERESTED: array[0..pred(MAX_RES_OBJECT_NOT_INTERESTED)] of widestring
```

**용도**:
- 랜덤 메시지 표시
- 게임 내 피드백

## 이미지 로딩 시스템

### 비트맵 로딩

#### 일반 비트맵

```pascal
function LoadD3DBitmap(const d3Device: TGfxDevice; 
                       fileName: string): integer
```

**지원 포맷**:
- 8비트 (팔레트)
- 15비트
- 16비트
- 24비트
- 32비트

#### 컬러 키 비트맵

```pascal
function LoadD3DBitmapEx(const d3Device: TGfxDevice; 
                         fileName: string; 
                         colorKey: longword): integer
```

**특징**:
- 지정된 컬러 키를 투명 처리
- 스프라이트에 사용

### JPEG 로딩

#### 파일에서 로딩

```pascal
function LoadD3DJpeg(const d3Device: TGfxDevice; 
                     fileName: string): integer
```

**처리**:
- USmJPEG.pas의 자체 구현 JPEG 디코더 사용
- 또는 Delphi Graphics 라이브러리 사용

#### 메모리에서 로딩

```pascal
function LoadD3DJpegFromMemory(const d3Device: TGfxDevice; 
                                pMemory: Pbyte; 
                                size: integer): integer
```

**처리**:
- 메모리 스트림 생성
- JPEG 디코딩
- 텍스처 생성

### 타일 로딩

```pascal
function LoadTile(const d3Device: TGfxDevice; 
                 fileName: string): integer
function LoadTileFromMemory(const d3Device: TGfxDevice; 
                            pMemory: Pbyte; 
                            size: integer): integer
```

**특징**:
- 타일 시트 이미지
- 컬러 키 처리

## 리소스 초기화

### 게임 시작 시 로딩

```pascal
procedure TGameMain.m_InitGfxResource()
begin
  // 텍스처 로딩
  g_hTexture := LoadTileFromMemory(...);
  g_hObject := LoadD3DBitmapExFromMemory(...);
  g_fontImage := LoadD3DBitmapFromMemory(...);
  
  // 텍스트 영역 생성
  g_textArea := TTextArea.Create(...);
  g_inputArea := TInputArea.Create(...);
  g_statusArea := TTextArea.Create(...);
end;
```

### 리소스 해제

```pascal
procedure TGameMain.m_DoneGfxResource()
begin
  // 텍스트 영역 해제
  g_textArea.Free();
  g_inputArea.Free();
  g_statusArea.Free();
  
  // 텍스처 해제
  g_d3Device.DestroyImage(g_fontImage);
  g_d3Device.DestroyImage(g_hObject);
  g_d3Device.DestroyImage(g_hTexture);
end;
```

## 메모리 관리

### 할당 패턴

1. **컴파일 타임**: 리소스 데이터는 실행 파일에 임베딩
2. **런타임**: 
   - 맵 데이터: 동적 할당
   - 이벤트 리스트: 동적 할당
   - 텍스처: Direct3D9이 관리

### 해제 패턴

- **명시적 해제**: `Free()` 메서드
- **자동 해제**: 스코프 종료 시
- **예외 처리**: 리소스 정리 보장

## 포팅 시 고려사항

### 리소스 포맷

- **현재**: 바이너리 임베딩
- **포팅**: 
  - 외부 파일로 분리
  - 또는 에셋 번들 시스템

### 이미지 포맷

- **현재**: BMP, JPEG (자체 구현)
- **포팅**: 
  - PNG, WebP 등 모던 포맷
  - 게임 엔진의 이미지 로더 활용

### 텍스트 리소스

- **현재**: 컴파일 타임 상수
- **포팅**: 
  - 외부 파일 (JSON/YAML)
  - 또는 현지화 시스템

### 스트림 시스템

- **현재**: 커스텀 스트림
- **포팅**: 
  - 표준 스트림 라이브러리
  - 또는 게임 엔진의 리소스 시스템
