# 원본 프로젝트 분석 요약

이 문서는 Phase 1.3에서 수행한 원본 프로젝트 분석의 요약입니다.

## 원본 프로젝트 개요

- **게임명**: AVEJ 1부
- **제작 연도**: 2005년
- **언어**: Object Pascal (Delphi 5)
- **플랫폼**: Windows (Win32)
- **장르**: 2D 타일맵 기반 RPG/어드벤처 게임

## 주요 파일 구조

### 메인 프로그램
- `mu_arae.dpr`: 프로그램 진입점, 윈도우 메시지 처리

### 핵심 게임 로직 (4개 파일)
- `UGameMain.pas`: 게임 메인 루프 및 전체 게임 상태 관리
- `UTileMap.pas`: 타일맵 관리, 이벤트 시스템, 맵 전환
- `UPlayer.pas`: 플레이어 및 NPC 클래스 계층
- `UConfig.pas`: 게임 설정 상수 및 타일 정의

### 게임 시스템 (5개 파일)
- `UInventory.pas`: 인벤토리 및 아이템 관리
- `UFocus.pas`: 포커스 시스템 (Look, Search, Talk, Enemy)
- `UTextArea.pas`: 텍스트 영역 렌더링 및 관리
- `UBook.pas`: 책/메모 시스템
- `UType.pas`: 공통 타입 정의

### 렌더링 시스템 (4개 파일)
- `USmD3D9.pas`: Direct3D9 래퍼 클래스
- `USmD3D9Ex.pas`: Direct3D9 확장 기능 (이미지 로딩 등)
- `USmHangul.pas`: 한글 렌더링 시스템
- `USmJpeg.pas`: JPEG 디코딩 (자체 구현)

### 입력 시스템 (1개 파일)
- `USmIme.pas`: 한글 IME (Input Method Editor) 처리

### 리소스 관리 (3개 파일)
- `UResource.pas`: 리소스 데이터 정의
- `UResString.pas`: 게임 내 텍스트 리소스
- `USmResManager.pas`: 리소스 스트림 관리

### 유틸리티 (2개 파일)
- `USmUtil.pas`: 공통 유틸리티 함수
- `UDebug.pas`: 디버그 기능 (FPS 표시 등)

### 맵 데이터 (7개 파일)
- `UMapData01.pas` ~ `UMapData06.pas`: 각 맵의 데이터 및 이벤트
- `UMapData_COSBEL01.pas`: 추가 맵 데이터

**총 25개의 Pascal Unit 파일**

## 주요 시스템

### 1. 게임 루프
- Windows 메시지 루프 기반
- 게임 틱 시스템
- 프레임 레이트 제어

### 2. 타일맵 시스템
- 타일 크기: 28x32 픽셀
- 타일 타입: Floor, Wall, Object, Stairs
- 맵 전환 시스템
- 이벤트 시스템 (On, Open, Read, Search, Action, Time)

### 3. 플레이어 시스템
- 클래스 계층: TPlayerBase -> TPlayer -> TMainPlayer, TNonPlayer
- 능력치 시스템 (Ability)
- 파라미터 시스템 (Parameter)
- 이동 및 충돌 감지

### 4. 렌더링 시스템
- Direct3D9 기반 2D 렌더링
- 타일맵 렌더링
- 스프라이트 렌더링
- 한글 텍스트 렌더링 (비트맵 폰트)

### 5. 입력 시스템
- 키보드 입력 (방향키, 액션 키)
- 한글 IME 입력 (대화 시스템)

### 6. 대화 시스템
- 키워드 기반 대화 처리
- 한글 입력 지원
- 텍스트 영역 렌더링

### 7. 인벤토리 시스템
- 아이템 타입: Key, Book, Poster, Memo
- 아이템 관리 (추가, 제거, 검색)
- 장비 시스템

### 8. 저장/로드 시스템
- 바이너리 파일 형식
- 플레이어 데이터 저장
- 인벤토리 데이터 저장
- 게임 상태 저장

## 주요 데이터 구조

### 타일
- 타일 ID: u32
- 타일 타입: Floor, Wall, Object, Stairs

### 플레이어
- 능력치: Strength, Intelligence, Dexterity, Vitality
- 파라미터: HP, MP, Level, Experience
- 위치: x, y 좌표
- 방향: Up, Down, Left, Right

### 아이템
- 타입: Key, Book, Poster, Memo
- 이름: String
- 설명: String

### 맵 데이터
- 맵 ID: u32
- 크기: width, height
- 타일 배열: 2D 배열
- 이벤트 배열: 이벤트 리스트
- NPC 스폰 정보

## 포팅 시 주요 고려사항

1. **렌더링**: Direct3D9 -> Bevy (wgpu)
2. **입력**: Windows API -> Bevy Input System
3. **파일 I/O**: Windows API -> Rust std::fs
4. **리소스**: Windows Resource -> Bevy Asset System
5. **한글 입력**: Windows IME -> Bevy Text Input
6. **한글 렌더링**: 비트맵 폰트 -> Bevy Text Rendering
7. **게임 루프**: Windows 메시지 루프 -> Bevy ECS 시스템

## 참조 문서

- `../reference/01-overview.md`: 프로젝트 개요
- `../reference/02-architecture.md`: 아키텍처 분석
- `../reference/03-rendering-system.md`: 렌더링 시스템 분석
- `../reference/04-game-logic.md`: 게임 로직 분석
- `../reference/05-player-system.md`: 플레이어 시스템 분석
- `../reference/06-inventory-system.md`: 인벤토리 시스템 분석
- `../reference/07-dialogue-system.md`: 대화 시스템 분석
- `../reference/08-map-system.md`: 맵 시스템 분석
- `../reference/10-data-structures.md`: 데이터 구조 상세 분석
