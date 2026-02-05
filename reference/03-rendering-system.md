# 렌더링 시스템 상세 분석

## 개요

AVEJ 게임의 렌더링 시스템은 Direct3D9을 기반으로 한 2D 스프라이트 렌더링 엔진입니다. 타일맵 기반 게임에 최적화되어 있으며, 한글 텍스트 렌더링을 위한 커스텀 폰트 시스템을 포함합니다.

## 렌더링 파이프라인

### 전체 렌더링 흐름

```mermaid
graph LR
    A[게임 루프 시작] --> B[D3D BeginScene]
    B --> C[화면 클리어]
    C --> D[월드 맵 렌더링]
    D --> E[그림자 렌더링]
    E --> F[벽 하단 렌더링]
    F --> G[플레이어 렌더링]
    G --> H[텍스트 영역 렌더링]
    H --> I[D3D EndScene]
    I --> J[Present/Flush]
    J --> K[다음 프레임]
```

## Direct3D9 래퍼 시스템

### USmD3D9.pas 구조

#### 클래스 계층

```
TGfxDevice (추상 클래스)
├─ Init(width, height, depth, isFullScreen)
├─ Done()
├─ CreateImage(width, height, memoryPool)
├─ DestroyImage(hImage)
├─ Clear(color)
├─ DrawImage(xDest, yDest, hImage, ...)
├─ DrawImageEx(xDest, yDest, hImage, opacity, lighten, angle, scale)
├─ BeginScene()
├─ EndScene()
└─ Flush()

TD3DDevice (TGfxDevice 구현)
├─ m_pD3D: IDirect3D9
├─ m_pD3DDevice: IDirect3DDevice9
├─ m_pRenderTarget: IDirect3DSurface9
└─ [Direct3D9 API 래핑]
```

### 초기화 프로세스

1. **Direct3D9 인스턴스 생성**
   ```pascal
   m_pD3D := Direct3DCreate9(D3D_SDK_VERSION);
   ```

2. **디바이스 생성**
   - 어댑터 선택 (기본 또는 보조)
   - 픽셀 포맷 결정 (16비트 또는 32비트)
   - Present 파라미터 설정
   - 디바이스 생성 (SOFTWARE_VERTEXPROCESSING)

3. **렌더 상태 설정**
   - Z-Buffer 활성화
   - 텍스처 스테이지 설정 (MODULATE)
   - 알파 블렌딩 설정
   - 클리핑 영역 설정

### 텍스처 관리

#### 텍스처 생성

```pascal
function TD3DDevice.CreateImage(width, height: integer; memoryPool: TMemoryPool): integer
```

**특징**:
- 텍스처 크기는 2의 거듭제곱으로 자동 조정 (필요시)
- 메모리 풀 선택 가능:
  - `mpManaged`: 관리형 메모리
  - `mpVideo`: 비디오 메모리
  - `mpSystem`: 시스템 메모리

#### 텍스처 정보 구조

```pascal
TTextureInfo = record
  wSize: longint;        // 실제 이미지 너비
  hSize: longint;        // 실제 이미지 높이
  wTexture: longint;     // 텍스처 너비 (2의 거듭제곱)
  hTexture: longint;     // 텍스처 높이 (2의 거듭제곱)
  pixelFormat: TD3DFORMAT;
  pTexture: IDirect3DTexture9;
end;
```

### 렌더링 함수

#### 기본 이미지 렌더링

```pascal
function DrawImage(xDest, yDest: integer; hImage: integer; 
                   xSour, ySour, wSour, hSour: integer): boolean
```

- 텍스처 좌표 자동 계산
- 4개의 정점으로 사각형 렌더링
- D3DPT_TRIANGLEFAN 사용

#### 확장 이미지 렌더링

```pascal
function DrawImageEx(xDest, yDest: integer; hImage: integer; 
                     xSour, ySour, wSour, hSour: integer;
                     opacity: longword = $FF; 
                     lighten: longword = $FFFFFF; 
                     angle: integer = 0; 
                     scale: integer = 100): boolean
```

**기능**:
- 투명도 조절 (opacity)
- 밝기 조절 (lighten)
- 회전 (angle)
- 스케일 (scale)
- 이미지 원점 선택 (ioLeftTop 또는 ioCenter)

#### 비트맵 복사

```pascal
function BitBlt(xDest, yDest: integer; const hImage: integer; 
                xSour, ySour, wSour, hSour: integer; 
                color: longword): boolean
```

- 폰트 렌더링에 사용
- 색상 마스크 적용 가능

### 블렌딩 모드

```pascal
TBlendingMode = (
  bmNormal,      // 일반 렌더링 (알파 블렌딩 없음)
  bmTransparent, // 투명도 테스트만
  bmAlpha,       // 알파 블렌딩
  bmShadow       // 그림자 렌더링
);
```

**렌더 상태 설정**:
- `bmNormal`: 알파 블렌딩 비활성화
- `bmTransparent`: 알파 테스트만 활성화
- `bmAlpha`: SRCALPHA + INVSRCALPHA 블렌딩
- `bmShadow`: ZERO + INVSRCALPHA 블렌딩

## 타일맵 렌더링

### 렌더링 순서

1. **바닥 타일 렌더링**
   - 플레이어 주변 타일만 렌더링 (SHOW_TILE_WIDTH x SHOW_TILE_HEIGHT)
   - 그림자 맵을 사용하여 가려진 타일 제외
   - 애니메이션 타일 처리

2. **그림자 렌더링**
   - 벽에 의해 가려진 영역에 그림자 폴리곤 렌더링
   - `MakeShadow()` 함수로 그림자 정점 계산

3. **벽 하단 렌더링**
   - 벽 타일의 하단 부분 렌더링
   - 플레이어가 벽 뒤에 있을 때 보이도록

4. **플레이어 렌더링**
   - Y 좌표 기준 정렬 (m_ySort)
   - 앞에서 뒤로 순서대로 렌더링

### 그림자 시스템

#### 그림자 맵 생성

```pascal
function ProcessMap(x, y: integer)
```

- 재귀적으로 플레이어 위치에서 시작
- 투과 가능한 타일만 그림자 맵에 표시
- 8방향으로 확장

#### 그림자 폴리곤 생성

```pascal
procedure MakeShadow(chara_x, chara_y: integer; 
                    block_x1, block_y1, block_x2, block_y2: single; 
                    out vertices: array of TfPoint)
```

- 플레이어 위치를 기준으로 블록의 그림자 계산
- 사각형 블록을 4개의 정점으로 변환
- 투영 변환 적용

### 타일 애니메이션

#### 애니메이션 처리

```pascal
procedure m_ApplyTileAnime(refTime: longword; var tile: integer)
```

**애니메이션 타입**:
- `OBJ_MOVEABLE_BASE..OBJ_MOVEABLE_END`: 오브젝트 애니메이션
- `WALL_MOVEABLE_BASE..WALL_MOVEABLE_END`: 벽 애니메이션

**애니메이션 패턴**:
- 문자열로 정의된 패턴 (예: 'ABCBAD')
- refTime을 기준으로 순환
- 카테고리별로 다른 애니메이션 속도

## 텍스트 렌더링 시스템

### UTextArea.pas 구조

#### TTextArea 클래스

```pascal
TTextArea = class
  m_display: integer;        // 렌더 타겟 (텍스처)
  m_offset: TPoint;          // 화면상 위치
  m_extent: TExtent;         // 영역 크기
  m_cursor: TPoint;          // 텍스트 커서 위치
  m_textColor: longword;     // 텍스트 색상
  m_fillColor: longword;     // 배경 색상
  m_isScroll: boolean;       // 스크롤 여부
end;
```

#### 렌더링 프로세스

1. **렌더 타겟 설정**
   ```pascal
   g_d3Device.SetRenderTarget(m_display);
   ```

2. **텍스트 렌더링**
   - `SmDrawText()` 또는 `SmDrawTextFit()` 호출
   - 한글 폰트 이미지 사용

3. **렌더 타겟 복원**
   ```pascal
   g_d3Device.SetRenderTarget(0);
   ```

4. **화면에 출력**
   ```pascal
   g_d3Device.DrawImage(m_offset.x, m_offset.y, m_display, ...);
   ```

### 한글 렌더링 (USmHangul.pas)

#### 한글 처리 프로세스

1. **유니코드 → 조합형 변환**
   ```pascal
   procedure ConvertUnicodeToJohap(const widecode: widechar; var johap: longword)
   ```
   - 유니코드 한글 ($AC00-$D7A3)을 자모로 분해
   - 초성(19개), 중성(21개), 종성(28개) 추출

2. **글리프 인덱스 계산**
   ```pascal
   function GlyphIndex(chCode: longword): longint
   ```
   - 자모를 글리프 테이블 인덱스로 변환
   - 초성/중성/종성별로 다른 테이블 사용

3. **글리프 렌더링**
   ```pascal
   function GetGlyph(index: longword; out jamoIndex: array of integer): boolean
   ```
   - 자모별 폰트 이미지 위치 계산
   - 종성 유무에 따라 다른 레이아웃

#### 폰트 이미지 구조

- **폰트 이미지**: `g_fontImage` (han1bit.bmp)
- **글리프 크기**: 8x16 픽셀
- **레이아웃**: 
  - 초성: 0-18 (19개)
  - 중성: 152-173 (21개)
  - 종성: 236-317 (28개)

#### 텍스트 렌더링 함수

```pascal
procedure SmDrawText(xDest, yDest: integer; 
                     const szText: widestring; 
                     color: longword; 
                     auxColor: longword; 
                     fnBitBlt: TFnBitBlt)
```

**특징**:
- 유니코드 문자열을 문자 단위로 처리
- 한글은 자모 단위로 렌더링
- ASCII 문자는 직접 렌더링
- 키워드 처리 (`{...}` 형식)

## 이미지 로딩 시스템 (USmD3D9Ex.pas)

### 지원 포맷

1. **BMP 파일**
   - 8비트, 15비트, 16비트, 24비트, 32비트 지원
   - 팔레트 지원 (8비트)
   - 컬러 키 지원

2. **JPEG 파일**
   - 자체 구현 JPEG 디코더 (USmJPEG.pas)
   - 또는 Delphi Graphics 라이브러리 사용

3. **메모리에서 로딩**
   - 임베딩된 리소스에서 직접 로딩
   - `LoadD3DBitmapFromMemory()`
   - `LoadD3DJpegFromMemory()`

### 이미지 로딩 프로세스

1. **파일/메모리에서 이미지 데이터 읽기**
2. **픽셀 포맷 변환** (필요시)
3. **텍스처 생성** (`CreateImage()`)
4. **픽셀 데이터 복사** (`AssignImage()`)
5. **텍스처 핸들 반환**

### 타일 이미지 로딩

```pascal
function LoadTile(const d3Device: TGfxDevice; fileName: string): integer
function LoadTileFromMemory(const d3Device: TGfxDevice; 
                            pMemory: Pbyte; size: integer): integer
```

- 타일 시트 이미지 로딩
- 컬러 키 처리 (투명 픽셀)

## 렌더링 최적화

### 클리핑

```pascal
procedure SetClip(x, y, w, h: integer)
```

- 뷰포트 설정으로 렌더링 영역 제한
- 월드 맵 영역과 텍스트 영역 분리

### 텍스처 바인딩 최적화

```pascal
procedure t_SetTexture(stage: integer; texture: IDirect3DBaseTexture9)
```

- 현재 바인딩된 텍스처와 비교
- 동일하면 바인딩 스킵
- 텍스처 스위칭 최소화

### 배치 렌더링

- 같은 텍스처를 사용하는 타일들을 연속으로 렌더링
- 텍스처 스위치 최소화

## 렌더링 성능

### 프레임 구조

1. **BeginScene()**: 렌더링 시작
2. **Clear()**: 백버퍼 클리어
3. **타일 렌더링**: 약 13x14 = 182개 타일
4. **플레이어 렌더링**: 최대 50명
5. **텍스트 렌더링**: 3개 영역
6. **EndScene()**: 렌더링 종료
7. **Present()**: 화면에 출력

### 최적화 기법

1. **가시성 컬링**: 그림자 맵으로 가려진 타일 제외
2. **거리 컬링**: 플레이어 주변만 렌더링
3. **텍스처 캐싱**: 자주 사용하는 텍스처 재사용
4. **정렬 최적화**: 플레이어 Y 좌표 기준 정렬

## 디버그 렌더링

### UDebug.pas 기능

1. **FPS 표시**
   ```pascal
   procedure Debug_DisplayFPS()
   ```
   - 초당 프레임 수 계산 및 표시

2. **좌표 표시**
   ```pascal
   procedure Debug_DisplayAxis()
   ```
   - 플레이어의 타일 좌표 표시

3. **치트 모드**
   - 타일 위치 표시
   - 이벤트 위치 표시
   - 맵 에디터 모드

## 포팅 시 고려사항

### Direct3D9 의존성

- **문제**: Direct3D9은 레거시 API
- **해결**: 모던 그래픽 API로 교체 필요
  - OpenGL 3.3+
  - Vulkan
  - Metal (macOS/iOS)
  - WebGL (웹)

### 텍스처 관리

- **현재**: Direct3D9 텍스처 직접 관리
- **포팅**: 게임 엔진의 텍스처 시스템 활용

### 렌더링 파이프라인

- **현재**: 즉시 모드 렌더링
- **포팅**: 배치 렌더링 또는 ECS 시스템 활용

### 한글 렌더링

- **현재**: 커스텀 폰트 시스템
- **포팅**: 
  - 시스템 폰트 사용
  - 또는 벡터 폰트 (TTF/OTF)
  - 또는 비트맵 폰트 유지
