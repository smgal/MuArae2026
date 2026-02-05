# Cursor 시작 프롬프트

프로젝트를 처음 clone한 후 Cursor에서 사용할 프롬프트입니다.

**사용 방법**: 아래 프롬프트를 복사하여 Cursor 채팅에 붙여넣으세요.

---

## 📋 복사하여 사용할 프롬프트

```
이 프로젝트는 2005년 Delphi/Pascal로 제작된 AVEJ 게임을 Rust + Bevy Engine으로 포팅하는 프로젝트입니다.

**프로젝트 구조:**
- `reference/` - 초기 분석 및 결정 기록 (Read-only, 레퍼런스용)
  - 원본 소스: `reference/REF_win32-game-avej-prototype/`
  - 분석 문서: `reference/01-overview.md` ~ `reference/23-cpp-to-rust-learning.md`
- `docs/` - 개발 계획서 및 진행 문서
  - 개발 계획서: `docs/01-development-plan.md` (11개 Phase, 상세 체크리스트)
  - 프로젝트 구조: `docs/02-rust-bevy-project-structure.md`

**기술 스택:** Rust + Bevy 0.18+ + Cursor
**최종 결정:** `reference/DECISION.md` 참조

**작업 요청:**
1. 프로젝트 현재 상태를 파악해주세요 (Cargo.toml 존재 여부, 진행된 Phase 확인)
2. `docs/01-development-plan.md`를 읽고 현재 진행 상황을 확인해주세요
3. 다음에 진행할 Phase와 작업 항목을 제시해주세요
4. 프로젝트가 아직 시작되지 않았다면 Phase 1부터 시작할 준비를 도와주세요

**중요 참조 문서:**
- 개발 계획서: `docs/01-development-plan.md`
- 프로젝트 구조: `docs/02-rust-bevy-project-structure.md`
- 원본 분석: `reference/01-overview.md`, `reference/02-architecture.md` 등
```

**또는 더 간결한 버전**: `.cursor-start.md` 파일 참조

---

## 🚀 사용 방법

1. 프로젝트 클론
   ```bash
   git clone <repository-url>
   cd PlanModeTest
   ```

2. Cursor에서 프로젝트 열기

3. 위 프롬프트를 Cursor 채팅에 복사하여 붙여넣기

4. AI가 프로젝트 상태를 파악하고 다음 단계를 제시함

## 💡 추가 요청 예시

### 프로젝트 초기 설정이 필요한 경우
```
프로젝트가 아직 시작되지 않았습니다. Phase 1의 체크리스트를 따라 프로젝트 초기 설정을 진행해주세요.
```

### 특정 Phase 진행 중인 경우
```
현재 Phase X를 진행 중입니다. 개발 계획서의 Phase X 체크리스트를 확인하고, 완료되지 않은 다음 작업 항목을 도와주세요.
```

### 특정 작업을 도와달라는 경우
```
개발 계획서의 Phase X, 작업 항목 Y를 진행하고 있습니다. 이 작업을 구현하는데 도움을 주세요.
참조 문서: reference/XX-system.md
```

### 에러 해결이 필요한 경우
```
에러가 발생했습니다:
[에러 메시지]

참조 문서를 확인하고 해결 방법을 제시해주세요.
```

## 📚 주요 문서 위치

- **개발 계획서**: `docs/01-development-plan.md`
- **프로젝트 구조**: `docs/02-rust-bevy-project-structure.md`
- **최종 결정**: `reference/DECISION.md`
- **원본 분석**: `reference/01-overview.md` ~ `reference/11-dependencies.md`
- **원본 소스**: `reference/REF_win32-game-avej-prototype/`
