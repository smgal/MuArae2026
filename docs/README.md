# AVEJ 게임 포팅 프로젝트 - 개발 문서

## 프로젝트 개요

**목표**: 2005년 Delphi/Pascal로 제작된 AVEJ 게임을 Rust + Bevy Engine으로 포팅

**선택된 기술 스택**:
- **언어**: Rust
- **게임 엔진**: Bevy 0.18+
- **개발 도구**: Cursor (AI 보조)
- **렌더링**: wgpu (Vulkan/Metal/DX12/WebGPU)

**개발자 배경**: C++ 20년 경력

## 문서 구조

### 핵심 설계 원칙 (필독)
- **[00-core-pillars.md](00-core-pillars.md)**: 절대 훼손해서는 안 되는 게임의 핵심 요소 및 폰트 규칙 (`DungGeunMo.ttf` 16px 고정)
- **[ui-spec-main-screen.md](ui-spec-main-screen.md)**: 메인 화면 UI 기획서 (시안 4-3 확정안, 와이어프레임·스크린샷·4종 표준 색감·상태 머신 명세)
- **[demo-residual-pressure-04.md](demo-residual-pressure-04.md)**: 플레이어블 SF 추리 데모 『잔압 04: 숨의 감속』 기획서 (테드 창 「숨」 + 「소프트웨어 객체의 생애 주기」 모티브, 3개 맵·도구 교차 조사·3종 엔딩)

### 개발 계획서
- **[01-development-plan.md](01-development-plan.md)**: 전체 개발 계획 및 체크리스트
- **[02-rust-bevy-project-structure.md](02-rust-bevy-project-structure.md)**: Rust + Bevy 프로젝트 구조 설계

### 현재 코드 아키텍처
- **[current-architecture/README.md](current-architecture/README.md)**: 현재 소스 기준 아키텍처 문서 모음
  - 디렉토리와 파일 역할
  - Bevy 부트스트랩, ECS 데이터 모델, 시스템 스케줄과 의존성
  - 렌더링, 카메라, 시야, 그림자와 자산 파이프라인
  - 플레이어 액션, 포커스, 맵 이벤트, Search/Look, 대화와 NPC
  - UI, 인벤토리, 저장/로드, 맵 전환의 현재 연결 상태
  - Mermaid 기반 구조·흐름·상태 다이어그램

### 향후 생성될 문서
- 구현 가이드
- API 문서
- 개발 진행 상황
- 문제 해결 가이드

## 초기 분석 및 결정 기록

초기 분석 및 플랫폼 선택 결정 과정은 **`../reference/` 디렉토리**에 보관되어 있습니다.

- **레퍼런스 문서**: `../reference/` 디렉토리 참조
- **최종 결정**: Rust + Bevy + Cursor (자세한 내용은 `../reference/DECISION.md`)
- **원본 소스 코드**: `../reference/REF_win32-game-avej-prototype/`

## 개발 시작하기

### 빠른 시작 (Cursor 사용 시)

1. **프로젝트 클론 후 Cursor에서 열기**
2. **프롬프트 복사**: 프로젝트 루트의 `.cursor-start.md` 또는 `CURSOR_PROMPT.md` 파일 내용을 복사
3. **Cursor 채팅에 붙여넣기**: AI가 프로젝트 상태를 파악하고 다음 단계를 제시함

### 수동 시작

1. **개발 계획서 확인**: [01-development-plan.md](01-development-plan.md)를 읽고 전체 계획을 이해합니다.
2. **프로젝트 구조 확인**: [02-rust-bevy-project-structure.md](02-rust-bevy-project-structure.md)를 참조하여 프로젝트 구조를 설정합니다.
3. **Phase 1부터 시작**: 개발 계획서의 Phase 1 체크리스트를 따라 개발을 시작합니다.

## 참조 자료

### 원본 분석 문서
- `../reference/` 디렉토리의 모든 문서
- 특히 `../reference/01-overview.md`부터 `../reference/11-dependencies.md`까지

### 원본 소스 코드
- `../reference/REF_win32-game-avej-prototype/`

### 외부 자료
- Bevy 공식 문서: https://bevyengine.org/learn/book/
- Rust 공식 문서: https://doc.rust-lang.org/
- Bevy 예제: https://github.com/bevyengine/bevy/tree/main/examples

## 개발 가이드라인

### 코드 스타일
- Rust 표준 코딩 스타일 준수
- `rustfmt` 사용
- `clippy` 사용

### 커밋 메시지
- 명확한 커밋 메시지 작성
- Phase와 작업 항목 명시
- 예: `[Phase 2] 타일맵 렌더링 시스템 구현`

### 테스트
- 각 Phase 완료 시 테스트 수행
- 기능별 단위 테스트 (선택)
- 통합 테스트

## 문제 해결

### 컴파일 에러
1. 에러 메시지 확인
2. Cursor AI에게 에러 설명 요청
3. 참조 문서 확인 (`../reference/`)
4. Bevy 문서 확인

### 런타임 에러
1. 로그 확인
2. 디버거 사용
3. Cursor AI에게 도움 요청

## 진행 상황 추적

각 Phase 완료 시 체크리스트를 확인하고, 다음 Phase로 진행합니다.

현재 진행 상황은 각 Phase의 체크리스트로 추적합니다.
