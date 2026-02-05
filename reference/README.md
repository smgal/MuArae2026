# AVEJ 게임 포팅 프로젝트 - 초기 분석 및 결정 기록

## 디렉토리 목적

이 디렉토리는 **AVEJ 게임 포팅 프로젝트의 초기 분석 및 플랫폼 선택 결정 과정**을 기록한 레퍼런스 문서입니다.

**특징:**
- **Read-only**: 초기 결정 과정의 기록으로, 수정하지 않음
- **레퍼런스**: 앞으로의 개발 과정에서 참조할 자료
- **독립적**: 향후 생성될 개발 문서와 구분

## 최종 결정

**선택된 플랫폼**: **Rust + Bevy Engine + Cursor**

**결정 일자**: 2026년 1월 31일

**결정 근거**:
- C++ 20년 경력 개발자의 빠른 Rust 학습 가능 (3-5일)
- Cursor AI 도움으로 학습 곡선 완화
- 장기적 이점: 메모리 안전성 + 성능
- 크로스 플랫폼 지원
- 모던한 ECS 아키텍처

## 문서 구조

### 1단계: 프로젝트 구조 분석 및 문서화

#### 기본 문서
- **[01-overview.md](01-overview.md)**: 프로젝트 개요 및 기본 정보
- **[02-architecture.md](02-architecture.md)**: 전체 아키텍처 분석
- **[03-rendering-system.md](03-rendering-system.md)**: 렌더링 시스템 상세 분석
- **[04-game-logic.md](04-game-logic.md)**: 게임 로직 시스템 분석
- **[05-player-system.md](05-player-system.md)**: 플레이어 시스템 분석

#### 서브시스템 문서
- **[06-inventory-system.md](06-inventory-system.md)**: 인벤토리 시스템 분석
- **[07-dialogue-system.md](07-dialogue-system.md)**: 대화 시스템 분석
- **[08-map-system.md](08-map-system.md)**: 맵 시스템 분석
- **[09-resource-management.md](09-resource-management.md)**: 리소스 관리 시스템 분석

#### 데이터 및 의존성
- **[10-data-structures.md](10-data-structures.md)**: 데이터 구조 및 저장 포맷 분석
- **[11-dependencies.md](11-dependencies.md)**: 의존성 분석
- **[13-migration-notes.md](13-migration-notes.md)**: 포팅 시 고려사항

### 2단계: 포팅 플랫폼 선정 및 비교 분석

- **[14-platform-comparison.md](14-platform-comparison.md)**: 플랫폼 비교 분석 및 최종 추천
- **[20-godot-learning-guide.md](20-godot-learning-guide.md)**: Godot 학습 가이드 (참고용)
- **[22-rust-cursor-analysis.md](22-rust-cursor-analysis.md)**: Rust + Cursor 분석
- **[23-cpp-to-rust-learning.md](23-cpp-to-rust-learning.md)**: C++ 개발자의 Rust 학습 곡선 분석

### 3단계: 포팅 프로젝트 계획 수립

- **[15-godot-project-structure.md](15-godot-project-structure.md)**: Godot + C# 프로젝트 구조 설계 (참고용)
- **[16-migration-strategy.md](16-migration-strategy.md)**: 포팅 전략 및 마이그레이션 계획 (일부 참고 가능)
- **[17-tech-stack.md](17-tech-stack.md)**: 기술 스택 상세 설계 (Godot 기준, 참고용)
- **[18-timeline.md](18-timeline.md)**: 개발 일정 및 마일스톤 계획 (일부 참고 가능)
- **[19-risks.md](19-risks.md)**: 위험 요소 및 대응 방안 (일부 참고 가능)
- **[21-development-tools.md](21-development-tools.md)**: 개발 도구 가이드 (Godot 기준, 참고용)

### 코드 레퍼런스

- **[12-code-reference/](12-code-reference/)**: 각 Unit 파일별 상세 코드 레퍼런스 (필요시 작성)

### 원본 프로젝트 소스 코드

- **[REF_win32-game-avej-prototype/](REF_win32-game-avej-prototype/)**: 원본 Delphi/Pascal 소스 코드

## 주요 결론

### 원본 프로젝트 분석

**원본 프로젝트 위치**: `reference/REF_win32-game-avej-prototype/`

**게임 정보:**
- AVEJ 1부 (2005년 제작)
- Delphi 5/Pascal + Direct3D9
- 2D 타일맵 기반 RPG/어드벤처 게임

**주요 시스템:**
- 타일맵 렌더링 시스템
- 플레이어/NPC 관리 시스템
- 이벤트 시스템 (On, Open, Read, Search, Action, Time)
- 인벤토리 시스템
- 대화 시스템 (한글 입력 지원)
- 저장/로드 시스템

### 플랫폼 비교 결과

**후보 3개:**
1. **Rust + Bevy Engine** (최종 선택)
2. C# + Godot Engine
3. TypeScript + Phaser 3

**선택 이유:**
- C++ 경력 개발자의 빠른 Rust 학습 (3-5일)
- Cursor AI 도움으로 개발 속도 향상
- 장기적 이점: 메모리 안전성 + 성능
- 크로스 플랫폼 지원
- 모던한 ECS 아키텍처

### 개발 일정 (초기 계획)

**총 개발 기간**: 약 12-16주 (3-4개월)

**C++ 경력자 + Cursor 사용 시:**
- **학습 시간**: 3-5일
- **개발 시간**: 14-18주
- **총 시간**: 약 3.5-4개월

## 문서 사용 가이드

### 레퍼런스로서 활용

이 문서들은 앞으로의 개발 과정에서 다음과 같이 활용됩니다:

1. **원본 구조 이해**: 01-11번 문서로 원본 게임 구조 파악
2. **시스템 분석**: 각 시스템 문서로 상세 구현 참조
3. **데이터 구조**: 10번 문서로 데이터 포맷 이해
4. **의존성 파악**: 11번 문서로 포팅 시 고려사항 확인

### 주의사항

- 이 문서들은 **초기 분석 단계**에서 작성됨
- 일부 문서는 **Godot 기준**으로 작성되어 있음 (참고용)
- 실제 Rust + Bevy 개발 시에는 **새로운 문서**가 생성될 예정
- 이 디렉토리는 **수정하지 않고** 레퍼런스로만 사용

## 다음 단계

이제 **Rust + Bevy**로 실제 개발을 시작합니다.

새로운 개발 문서는 별도의 디렉토리(`docs/` 또는 `development/`)에 생성될 예정입니다.

## 라이선스 및 저작권

- **원본 게임**: 2005년 제작, 원작자 소유
- **타일 리소스**: Origin사의 2400AD 게임에서 캡처 (Origin사 저작권)
- **분석 문서**: 이 프로젝트의 분석 및 계획 문서
