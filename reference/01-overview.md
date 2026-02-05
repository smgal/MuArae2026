# AVEJ 게임 프로젝트 개요

## 프로젝트 정보

- **게임명**: AVEJ 1부
- **프로젝트명**: mu_arae
- **제작 연도**: 2005년
- **제작 목적**: 비전속으로 10주년 기념 게임
- **원본 저장소**: `reference/REF_win32-game-avej-prototype/`

## 기술 스택

### 개발 환경
- **언어**: Object Pascal (Delphi 5)
- **컴파일러**: Delphi 5 / Turbo Delphi
- **플랫폼**: Windows (Win32)

### 주요 라이브러리 및 API
- **그래픽**: Direct3D 9 (Direct3D9.pas)
- **입력**: Windows API (Messages, Keyboard, IME)
- **파일 I/O**: Windows API (파일 스트림)
- **리소스**: Windows Resource (임베딩된 리소스)

### 외부 의존성
- **JEDI Project**: Direct3D9.pas, jedi.inc (JEDI 프로젝트 저작권)
- **Delphi VCL**: USmUtil.pas의 일부 문자열 함수 (Delphi VCL 소스)
- **타일 리소스**: Origin사의 2400AD 게임에서 캡처 (Origin사 저작권)

## 게임 장르 및 특징

### 장르
- **타입**: 2D 타일맵 기반 RPG/어드벤처 게임
- **시점**: 탑뷰 (Top-down view)
- **렌더링**: 타일 기반 2D 스프라이트 렌더링

### 주요 게임플레이 요소
1. **타일맵 탐험**: 여러 맵을 탐험하며 진행
2. **플레이어 이동**: 방향키로 캐릭터 이동
3. **상호작용**: 
   - Look (Q): 주변 오브젝트 관찰
   - Search (S): 오브젝트 검색
   - Talk (W): NPC와 대화
   - Action (A): 액션 수행
4. **인벤토리 시스템**: 아이템 수집 및 관리
5. **대화 시스템**: 한글 입력을 통한 NPC 대화
6. **이벤트 시스템**: 맵 기반 이벤트 처리
7. **저장/로드**: 게임 진행 상태 저장 및 불러오기

## 화면 구성

- **해상도**: 800x600 (기본), 풀스크린 지원
- **색상 깊이**: 16비트
- **주요 영역**:
  - 월드 맵 영역: 좌측 상단 (타일맵 표시)
  - 텍스트 영역: 우측 상단 (대화/메시지 표시)
  - 입력 영역: 우측 중앙 (한글 입력)
  - 상태 영역: 좌측 하단 (플레이어 상태/인벤토리)

## 프로젝트 구조

### 파일 구성
총 25개의 Pascal Unit 파일과 1개의 메인 프로그램 파일로 구성:

#### 메인 프로그램
- `mu_arae.dpr`: 프로그램 진입점, 윈도우 메시지 처리

#### 핵심 게임 로직
- `UGameMain.pas`: 게임 메인 루프 및 전체 게임 상태 관리
- `UTileMap.pas`: 타일맵 관리, 이벤트 시스템, 맵 전환
- `UPlayer.pas`: 플레이어 및 NPC 클래스 계층
- `UConfig.pas`: 게임 설정 상수 및 타일 정의

#### 게임 시스템
- `UInventory.pas`: 인벤토리 및 아이템 관리
- `UFocus.pas`: 포커스 시스템 (Look, Search, Talk, Enemy)
- `UTextArea.pas`: 텍스트 영역 렌더링 및 관리
- `UBook.pas`: 책/메모 시스템
- `UType.pas`: 공통 타입 정의

#### 렌더링 시스템
- `USmD3D9.pas`: Direct3D9 래퍼 클래스
- `USmD3D9Ex.pas`: Direct3D9 확장 기능 (이미지 로딩 등)
- `USmHangul.pas`: 한글 렌더링 시스템
- `USmJpeg.pas`: JPEG 디코딩 (자체 구현)

#### 입력 시스템
- `USmIme.pas`: 한글 IME (Input Method Editor) 처리

#### 리소스 관리
- `UResource.pas`: 리소스 데이터 정의
- `UResString.pas`: 게임 내 텍스트 리소스
- `USmResManager.pas`: 리소스 스트림 관리

#### 유틸리티
- `USmUtil.pas`: 공통 유틸리티 함수
- `UDebug.pas`: 디버그 기능 (FPS 표시 등)

#### 맵 데이터
- `UMapData01.pas` ~ `UMapData06.pas`: 각 맵의 데이터 및 이벤트
- `UMapData_COSBEL01.pas`: 추가 맵 데이터

#### 외부 라이브러리
- `Direct3D9.pas`: Direct3D9 API 바인딩 (JEDI 프로젝트)

## 게임 데이터

### 맵 시스템
- 총 7개의 맵 (SCRIPT_MY_APART ~ SCRIPT_COSTABELLA_LV2)
- 각 맵은 문자열 배열로 정의된 타일 데이터
- 이벤트 데이터: 맵 위치별 이벤트 정의
- NPC 데이터: 맵 내 NPC 배치 정보

### 아이템 시스템
- 일반 아이템: 열쇠, TV 리모컨, 위스키 등
- 책 아이템: 게임 내 서적 (6종)
- 포스터 아이템: 게임 내 포스터 (1종)
- 메모 아이템: 게임 내 메모 (3종)

### 저장 시스템
- 저장 위치: Windows 임시 디렉토리 (`tempsav02.data`)
- 저장 내용:
  - 이벤트 플래그
  - 맵 데이터
  - 플레이어 데이터
  - 인벤토리 데이터

## 빌드 정보

### 빌드 요구사항
- **Delphi 5**: 바로 빌드 가능
- **Turbo Delphi**: {J} 옵션과 일부 const 수정 필요

### 리소스 파일
- `netoneto.res`: Windows 리소스 파일 (아이콘 등)

## 저작권 정보

1. **Direct3D9.pas, jedi.inc**: JEDI 프로젝트 저작권법 준수
2. **USmUtil.pas**: 일부 함수는 Delphi VCL 소스에서 가져옴
3. **타일 리소스**: Origin사의 2400AD 게임에서 캡처 (Origin사 저작권)
4. **기타**: Delphi 소스와 리소스는 원작자 소유

## 포팅 목표

이 프로젝트는 2005년에 제작된 게임을 2026년 최신 기술 스택으로 포팅하기 위한 분석 및 계획 문서입니다.

### 포팅 목표
- 크로스 플랫폼 지원 (Windows, macOS, Linux, 가능하면 웹)
- 모던한 게임 엔진 활용
- 유지보수 가능한 코드베이스
- 기존 게임플레이 보존
